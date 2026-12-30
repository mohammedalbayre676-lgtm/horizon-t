//! Rust-owned frontend records. Retail player files are never written here.
use std::{
    fs,
    hash::{BuildHasher, RandomState},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use terraria_core::menu_ui::{GameSettings, PlayerMenuEntry, WorldMenuEntry};
use terraria_core::minimap::Minimap;
use terraria_player::{player_state::PlayerState, save::PlayerSaveData};
use terraria_world_format::{WorldHeader, WorldStorage};

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
const EXPLORATION_MAGIC: &[u8; 8] = b"HTMAP\x01\0\0";

/// Give separately created worlds distinct identities even when their terrain seed matches.
pub fn new_world_instance_id() -> [u8; 16] {
    let random = RandomState::new();
    let mut id = [0; 16];
    id[..8].copy_from_slice(&random.hash_one(0_u8).to_le_bytes());
    id[8..].copy_from_slice(&random.hash_one(1_u8).to_le_bytes());
    id
}

fn append_hex_id(output: &mut String, id: [u8; 16]) {
    use std::fmt::Write as _;
    for byte in id {
        write!(output, "{byte:02x}").expect("writing to String cannot fail");
    }
}

pub struct ProfileStore {
    pub root: PathBuf,
}

pub struct ImportedPlayer {
    pub profile: PathBuf,
    pub source_archive: PathBuf,
    pub source_version: u32,
    pub name: String,
}
impl ProfileStore {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
    pub fn recover_all_pending_checkpoints(&self) {
        let folder = self.root.join("worlds");
        let Ok(files) = fs::read_dir(&folder) else {
            return;
        };
        for entry in files.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "htckpt")
                || !entry.file_type().is_ok_and(|kind| kind.is_file())
            {
                continue;
            }
            let world_path = path.with_extension("wld");
            let Ok(_lock) = terraria_world_format::WorldSessionLock::try_acquire(&world_path)
            else {
                // Actively owned by another live Horizon-T process; never touch its journal.
                continue;
            };
            if let Err(err) =
                crate::checkpoint_journal::recover_locked_world(&self.root, &world_path)
            {
                tracing::warn!(%err, ?world_path, "Could not reconcile pending checkpoint journal");
            }
        }
    }

    pub fn read_players(&self) -> (Vec<PlayerMenuEntry>, Vec<String>) {
        self.recover_all_pending_checkpoints();
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let files = match fs::read_dir(self.root.join("players")) {
            Ok(files) => files,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (entries, errors),
            Err(e) => {
                return (
                    entries,
                    vec![format!("Player folder could not be read: {e}")],
                )
            }
        };
        for entry in files.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "plr")
                || !entry.file_type().is_ok_and(|t| t.is_file())
            {
                continue;
            }
            match PlayerSaveData::load_from_file(&path) {
                Ok(data) => entries.push(PlayerMenuEntry {
                    name: data.name,
                    difficulty_label: data.difficulty.name().into(),
                    max_hp: data.max_hp,
                    max_mana: data.max_mana,
                    path: Some(path.to_string_lossy().into_owned()),
                }),
                Err(error) => errors.push(format!("Cannot load {}: {error}", path.display())),
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));
        (entries, errors)
    }
    pub fn create_player(&self, data: &PlayerSaveData) -> Result<PathBuf, String> {
        let path = self.unique_player_path()?;
        self.write_player(&path, data)?;
        Ok(path)
    }
    pub fn owned_player_path(&self, path: &Path) -> Option<PathBuf> {
        self.owned_file_path(path, "players", "plr")
    }

    pub fn owned_world_path(&self, path: &Path) -> Option<PathBuf> {
        self.owned_file_path(path, "worlds", "wld")
    }

    pub fn owned_world_destination(&self, path: &Path) -> Result<Option<PathBuf>, String> {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Ok(None);
        };
        if path.extension().is_none_or(|extension| extension != "wld") {
            return Ok(None);
        }
        let directory = self.root.join("worlds");
        if parent == directory {
            fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        }
        let (Ok(parent), Ok(directory)) = (parent.canonicalize(), directory.canonicalize()) else {
            return Ok(None);
        };
        Ok((parent == directory).then(|| directory.join(name)))
    }

    fn owned_file_path(&self, path: &Path, directory: &str, extension: &str) -> Option<PathBuf> {
        if path.extension().is_none_or(|e| e != extension)
            || !path.symlink_metadata().ok()?.file_type().is_file()
        {
            return None;
        }
        let owned = self.root.join(directory).canonicalize().ok()?;
        let canonical = path.canonicalize().ok()?;
        (canonical.parent() == Some(owned.as_path())).then_some(canonical)
    }

    pub fn world_save_path(&self, id: [u8; 16]) -> PathBuf {
        let mut file = String::from("world-");
        append_hex_id(&mut file, id);
        file.push_str(".wld");
        self.root.join("worlds").join(file)
    }

    pub fn read_worlds(&self) -> (Vec<WorldMenuEntry>, Vec<String>) {
        self.recover_all_pending_checkpoints();
        let folder = self.root.join("worlds");
        let files = match fs::read_dir(&folder) {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return (Vec::new(), Vec::new())
            }
            Err(error) => {
                return (
                    Vec::new(),
                    vec![format!("World folder could not be read: {error}")],
                )
            }
        };
        let mut worlds = Vec::new();
        let mut errors = Vec::new();
        for entry in files.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|s| s != "wld")
                || !entry.file_type().is_ok_and(|kind| kind.is_file())
            {
                continue;
            }
            match WorldStorage::load_header_from_file(&path) {
                Ok(header) => worlds.push(world_entry(
                    &header,
                    Some(path.to_string_lossy().into_owned()),
                    false,
                )),
                Err(error) => errors.push(format!("Cannot read world {}: {error}", path.display())),
            }
        }
        worlds.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));
        (worlds, errors)
    }

    fn exploration_path(&self, player: &Path, world: &WorldHeader) -> Result<PathBuf, String> {
        let mut profile = self
            .owned_player_path(player)
            .ok_or("Map requires an owned profile")?;
        let mut suffix = format!("{}-", world.world_id);
        append_hex_id(&mut suffix, world.unique_id);
        profile.set_extension(format!("{suffix}.htmap"));
        Ok(profile)
    }

    pub fn load_exploration(
        &self,
        player: &Path,
        world: &WorldHeader,
        map: &mut Minimap,
    ) -> Result<(), String> {
        let path = self.exploration_path(player, world)?;
        read_exploration(&path, map).map_err(|e| e.to_string())
    }

    pub fn save_exploration(
        &self,
        player: &Path,
        world: &WorldHeader,
        map: &mut Minimap,
    ) -> Result<(), String> {
        let path = self.exploration_path(player, world)?;
        let backup = path.with_extension("bak");
        let lock_path = path.with_extension("htmap-lock");
        for destination in [&path, &backup, &lock_path] {
            match destination.symlink_metadata() {
                Ok(entry) if !entry.file_type().is_file() => {
                    return Err("Exploration destination is not a regular file".into());
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        // Hold a separate file lock across the read, merge, backup, and replacement.
        let lock = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)
            .map_err(|e| e.to_string())?;
        lock.lock().map_err(|e| e.to_string())?;
        if let Err(error) = read_exploration(&path, map) {
            if error.kind() != io::ErrorKind::InvalidData {
                return Err(error.to_string());
            }
            tracing::warn!(%error, "Replacing malformed exploration file with a backup");
        }
        let mut bytes = Vec::with_capacity(16 + map.exploration_bits().len());
        bytes.extend_from_slice(&exploration_header(map));
        bytes.extend_from_slice(map.exploration_bits());
        atomic_write(&path, &bytes)
    }
    fn unique_player_path(&self) -> Result<PathBuf, String> {
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let path = self.root.join("players").join(format!(
            "player_{time}_{}.plr",
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        Ok(path)
    }

    pub fn import_retail(&self, source: &Path) -> Result<ImportedPlayer, String> {
        use terraria_player::retail_preview::RetailPlayerPreview;
        let bytes = RetailPlayerPreview::read_source_file(source)?;
        let preview = RetailPlayerPreview::from_bytes(&bytes)?;
        let path = self.unique_player_path()?;
        let archive = path.with_extension("retail-source");
        fs::create_dir_all(path.parent().ok_or("Missing profile directory")?)
            .map_err(|e| e.to_string())?;
        // Store exact source bytes first. An import never replaces its source file.
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&archive)
            .map_err(|e| e.to_string())?;
        if let Err(error) = file.write_all(&bytes).and_then(|_| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&archive);
            return Err(error.to_string());
        }
        drop(file);
        if let Err(error) = self.write_player(&path, &preview.to_owned_profile()) {
            let _ = fs::remove_file(&archive);
            return Err(error);
        }
        Ok(ImportedPlayer {
            profile: path,
            source_archive: archive,
            source_version: preview.version,
            name: preview.name,
        })
    }
    pub fn write_player(&self, path: &Path, data: &PlayerSaveData) -> Result<(), String> {
        let mut staged = self.stage_player_write(Some(path), data)?;
        staged.commit()?;
        Ok(())
    }

    /// Phase 1 of a coupled player+world checkpoint save: validates destination safety,
    /// checks destination writability, and writes+syncs encrypted `.plr` bytes to a unique
    /// staging temp file without modifying the live `.plr` file until `commit()` is called.
    pub fn stage_player_write(
        &self,
        existing: Option<&Path>,
        data: &PlayerSaveData,
    ) -> Result<StagedPlayerWrite, String> {
        let dir = self.root.join("players");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = match existing {
            Some(p) => p.to_path_buf(),
            None => self.unique_player_path()?,
        };
        let parent = path
            .parent()
            .ok_or("Player file has no parent")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if parent != dir.canonicalize().map_err(|e| e.to_string())?
            || path.extension().is_none_or(|e| e != "plr")
        {
            return Err("Player writes must stay in the Rust-owned players folder".into());
        }
        let bak = path.with_extension("bak");
        for dest in [&path, &bak] {
            match dest.symlink_metadata() {
                Ok(m) if m.file_type().is_symlink() => {
                    return Err("Refusing a linked player destination".into());
                }
                Ok(m) if !m.file_type().is_file() => {
                    return Err(format!(
                        "Player save destination is not a regular file: {}",
                        dest.display()
                    ));
                }
                Ok(m) if m.permissions().readonly() => {
                    return Err(format!(
                        "Player save destination is read-only: {}",
                        dest.display()
                    ));
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        let bytes = data.to_encrypted_plr_bytes()?;
        let temp = path.with_extension(format!(
            "tmp.{}.{}",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        let write_res = (|| -> io::Result<()> {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(err) = write_res {
            let _ = fs::remove_file(&temp);
            return Err(err.to_string());
        }
        let sha256 = crate::checkpoint_journal::sha256(&bytes);
        Ok(StagedPlayerWrite {
            target: path,
            temp,
            sha256,
            committed: false,
        })
    }
    pub fn load_settings(&self) -> Result<GameSettings, String> {
        match fs::read_to_string(self.root.join("settings.ini")) {
            Ok(text) => {
                let mut values = std::collections::HashMap::new();
                for line in text.lines() {
                    let (key, value) = line.split_once('=').ok_or("Malformed settings line")?;
                    if values.insert(key, value).is_some() {
                        return Err("Duplicate setting".into());
                    }
                }
                if values.len() != 6 || values.get("version") != Some(&"1") {
                    return Err("Unsupported settings layout".into());
                }
                let number = |key| {
                    values
                        .get(key)
                        .ok_or("Missing setting")?
                        .parse::<f32>()
                        .map_err(|_| "Invalid numeric setting")
                };
                let boolean = |key| {
                    values
                        .get(key)
                        .ok_or("Missing setting")?
                        .parse::<bool>()
                        .map_err(|_| "Invalid boolean setting")
                };
                let settings = GameSettings {
                    music_volume: number("music_volume")?,
                    sound_volume: number("sound_volume")?,
                    parallax_enabled: boolean("parallax_enabled")?,
                    vsync_enabled: boolean("vsync_enabled")?,
                    ui_scale: number("ui_scale")?,
                };
                if !settings.music_volume.is_finite()
                    || !(0.0..=1.0).contains(&settings.music_volume)
                    || !settings.sound_volume.is_finite()
                    || !(0.0..=1.0).contains(&settings.sound_volume)
                    || !settings.ui_scale.is_finite()
                    || !(0.5..=2.0).contains(&settings.ui_scale)
                {
                    return Err("Invalid settings range".into());
                }
                Ok(settings)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(GameSettings::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save_settings(&self, settings: &GameSettings) -> Result<(), String> {
        let text=format!("version=1\nmusic_volume={}\nsound_volume={}\nparallax_enabled={}\nvsync_enabled={}\nui_scale={}\n",settings.music_volume,settings.sound_volume,settings.parallax_enabled,settings.vsync_enabled,settings.ui_scale);
        atomic_write(&self.root.join("settings.ini"), text.as_bytes())
    }
}

fn exploration_header(map: &Minimap) -> [u8; 16] {
    let (width, height) = map.dimensions();
    let mut header = [0; 16];
    header[..8].copy_from_slice(EXPLORATION_MAGIC);
    header[8..12].copy_from_slice(&(width as u32).to_le_bytes());
    header[12..16].copy_from_slice(&(height as u32).to_le_bytes());
    header
}

fn read_exploration(path: &Path, map: &mut Minimap) -> io::Result<()> {
    match path.symlink_metadata() {
        Ok(entry) if !entry.file_type().is_file() => {
            return Err(io::Error::other("Exploration path is not a regular file"));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    let expected_size = 16 + map.exploration_bits().len();
    let mut bytes = Vec::with_capacity(expected_size);
    fs::File::open(path)?
        .take(expected_size as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() != expected_size
        || bytes[..16] != exploration_header(map)
        || !map.merge_exploration_bits(&bytes[16..])
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Exploration format or dimensions do not match",
        ));
    }
    Ok(())
}

pub struct StagedPlayerWrite {
    target: PathBuf,
    temp: PathBuf,
    sha256: [u8; 32],
    committed: bool,
}

impl StagedPlayerWrite {
    pub fn target_path(&self) -> &Path {
        &self.target
    }

    pub fn temp_path(&self) -> &Path {
        &self.temp
    }

    pub fn sha256(&self) -> [u8; 32] {
        self.sha256
    }

    pub fn disarm(mut self) {
        self.committed = true;
    }

    pub fn commit(&mut self) -> Result<PathBuf, String> {
        let bak = self.target.with_extension("bak");
        for dest in [&self.target, &bak] {
            match dest.symlink_metadata() {
                Ok(m) if m.file_type().is_symlink() => {
                    return Err("Refusing a linked player destination".into());
                }
                Ok(m) if !m.file_type().is_file() => {
                    return Err(format!(
                        "Player save destination is not a regular file: {}",
                        dest.display()
                    ));
                }
                Ok(m) if m.permissions().readonly() => {
                    return Err(format!(
                        "Player save destination is read-only: {}",
                        dest.display()
                    ));
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        if self.target.exists() {
            fs::copy(&self.target, &bak).map_err(|e| e.to_string())?;
        }
        fs::rename(&self.temp, &self.target).map_err(|e| e.to_string())?;
        self.committed = true;
        Ok(self.target.clone())
    }
}

impl Drop for StagedPlayerWrite {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.temp);
        }
    }
}

pub(crate) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(path.parent().ok_or("Missing destination folder")?)
        .map_err(|e| e.to_string())?;
    let temp = path.with_extension(format!(
        "tmp.{}.{}",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    let mut created = false;
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        created = true;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if path.exists() {
            fs::copy(path, path.with_extension("bak"))?;
        }
        fs::rename(&temp, path)
    })();
    if result.is_err() && created {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|e| e.to_string())
}

pub fn snapshot(player: &PlayerState, previous: Option<&PlayerSaveData>) -> PlayerSaveData {
    let mut data = PlayerSaveData::from_player(player);
    if let Some(old) = previous {
        data.difficulty = old.difficulty;
        data.play_time_seconds = old.play_time_seconds;
        data.spawn_point = old.spawn_point;
        data.spawn_points = old.spawn_points.clone();
        data.dyes = old.dyes;
        data.hair = old.hair;
        data.hair_color = old.hair_color;
        data.skin_color = old.skin_color;
        data.eye_color = old.eye_color;
        data.shirt_color = old.shirt_color;
        data.under_shirt_color = old.under_shirt_color;
        data.pants_color = old.pants_color;
        data.shoe_color = old.shoe_color;
    }
    data
}

pub fn world_entry(
    header: &terraria_world_format::WorldHeader,
    path: Option<String>,
    is_protected: bool,
) -> terraria_core::menu_ui::WorldMenuEntry {
    terraria_core::menu_ui::WorldMenuEntry {
        name: header.world_name.clone(),
        size_label: match header.max_tiles_x {
            4200 => "Small",
            6400 => "Medium",
            8400 => "Large",
            _ => "Custom",
        }
        .into(),
        difficulty_label: match header.game_mode {
            1 => "Expert",
            2 => "Master",
            3 => "Journey",
            _ => "Classic",
        }
        .into(),
        evil_label: if header.crimson {
            "Crimson"
        } else {
            "Corruption"
        }
        .into(),
        path,
        is_protected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration_saves_merge_and_are_scoped_to_character_and_world() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProfileStore::new(dir.path().to_path_buf());
        let character = PlayerSaveData::new("Scout");
        let player = store.create_player(&character).unwrap();
        let other_player = store.create_player(&character).unwrap();
        let world = WorldHeader {
            world_id: 7,
            unique_id: new_world_instance_id(),
            ..WorldHeader::default()
        };
        let mut other_world = world.clone();
        other_world.unique_id = new_world_instance_id();
        assert_ne!(world.unique_id, other_world.unique_id);

        let save = |x, y| {
            let mut map = Minimap::new(10, 7);
            map.reveal(x, y);
            store.save_exploration(&player, &world, &mut map).unwrap();
        };
        std::thread::scope(|scope| {
            scope.spawn(|| save(0, 0));
            scope.spawn(|| save(9, 6));
        });

        let mut restored = Minimap::new(10, 7);
        store
            .load_exploration(&other_player, &world, &mut restored)
            .unwrap();
        store
            .load_exploration(&player, &other_world, &mut restored)
            .unwrap();
        assert_eq!(restored.exploration_bits(), &[0; 9]);
        store
            .load_exploration(&player, &world, &mut restored)
            .unwrap();
        assert!(restored.explored(0, 0));
        assert!(restored.explored(9, 6));
        assert!(!restored.explored(8, 6));

        let path = store.exploration_path(&player, &world).unwrap();
        let mut malformed = fs::read(&path).unwrap();
        assert_eq!(malformed.len(), 16 + 9);
        *malformed.last_mut().unwrap() |= 0x80;
        fs::write(&path, &malformed).unwrap();
        restored.clear();
        assert!(store
            .load_exploration(&player, &world, &mut restored)
            .is_err());
        assert_eq!(restored.exploration_bits(), &[0; 9]);
        save(4, 3);
        assert_eq!(fs::read(path.with_extension("bak")).unwrap(), malformed);
        store
            .load_exploration(&player, &world, &mut restored)
            .unwrap();
        assert!(restored.explored(4, 3));
    }

    #[test]
    fn native_import_preserves_complete_source_and_survives_owned_profile_updates() {
        let dir = tempfile::tempdir().unwrap();
        let hex =
            include_str!("../../../crates/player/tests/fixtures/native-v315-prefix.hex").trim();
        let bytes: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let source = dir.path().join("original.plr");
        fs::write(&source, &bytes).unwrap();
        let store = ProfileStore::new(dir.path().join("owned"));
        let receipt = store.import_retail(&source).unwrap();
        assert_eq!(receipt.source_version, 315);
        assert_eq!(receipt.name, "Fixture315");
        assert_eq!(fs::read(&source).unwrap(), bytes);
        assert_eq!(fs::read(&receipt.source_archive).unwrap(), bytes);
        let previous = PlayerSaveData::load_from_file(&receipt.profile).unwrap();
        let mut runtime = previous.clone().into_state_and_inventory().0;
        runtime.hp = 63;
        store
            .write_player(&receipt.profile, &snapshot(&runtime, Some(&previous)))
            .unwrap();
        let saved = PlayerSaveData::load_from_file(&receipt.profile).unwrap();
        assert_eq!(saved.hp, 63);
        assert_eq!(saved.dyes, previous.dyes);
        assert_eq!(saved.inventory[0], previous.inventory[0]);
        assert_eq!(
            ProfileStore::new(store.root.clone()).read_players().0.len(),
            1
        );
        assert_eq!(fs::read(&receipt.source_archive).unwrap(), bytes);
        assert_eq!(fs::read(&source).unwrap(), bytes);
        let again = store.import_retail(&source).unwrap();
        assert_ne!(receipt.profile, again.profile);
        assert_eq!(store.read_players().0.len(), 2);
    }

    #[test]
    fn unsupported_or_corrupt_import_creates_no_owned_files() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("bad.plr");
        let store = ProfileStore::new(dir.path().join("owned"));
        fs::write(&source, b"not a player").unwrap();
        assert!(store.import_retail(&source).is_err());
        assert!(!store.root.exists());
        let mut future = 316u32.to_le_bytes().to_vec();
        future.extend_from_slice(b"relogic\x03");
        fs::write(&source, &future).unwrap();
        assert!(store.import_retail(&source).is_err());
        assert!(!store.root.exists());
        assert_eq!(fs::read(source).unwrap(), future);
    }

    #[test]
    fn owned_profiles_survive_restart_and_reject_external_writes() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProfileStore::new(dir.path().join("owned"));
        let original = PlayerSaveData::new("../Name is not a path");
        let path = store.create_player(&original).unwrap();
        let mut changed = original.clone();
        changed.hp = 63;
        store.write_player(&path, &changed).unwrap();
        assert_eq!(PlayerSaveData::load_from_file(&path).unwrap().hp, 63);
        assert_eq!(
            PlayerSaveData::load_from_file(path.with_extension("bak"))
                .unwrap()
                .hp,
            100
        );
        let restarted = ProfileStore::new(store.root.clone());
        assert_eq!(restarted.read_players().0.len(), 1);
        assert!(store
            .write_player(&dir.path().join("external.plr"), &changed)
            .is_err());
        assert!(!dir.path().join("external.plr").exists());
        fs::write(store.root.join("players/broken.plr"), b"bad").unwrap();
        let (players, errors) = store.read_players();
        assert_eq!(players.len(), 1);
        assert_eq!(errors.len(), 1);
    }
    #[test]
    fn settings_persist_and_malformed_values_are_reported() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProfileStore::new(dir.path().join("owned"));
        let mut settings = store.load_settings().unwrap();
        settings.sound_volume = 0.25;
        settings.vsync_enabled = false;
        store.save_settings(&settings).unwrap();
        assert_eq!(store.load_settings().unwrap(), settings);
        settings.sound_volume = 0.5;
        store.save_settings(&settings).unwrap();
        assert_eq!(store.load_settings().unwrap().sound_volume, 0.5);
        fs::write(store.root.join("settings.ini"), b"not valid settings").unwrap();
        assert!(store.load_settings().is_err());
    }
}
