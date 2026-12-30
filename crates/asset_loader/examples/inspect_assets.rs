//! Local-only sprite inspection; decoded retail assets remain in ignored build output.
use terraria_asset_loader::manager::AssetManager;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let manager = AssetManager::new(None);
    let output = std::path::Path::new("target/asset-inspection");
    std::fs::create_dir_all(output)?;
    for name in std::env::args().skip(1) {
        if !std::path::Path::new(&name).components().all(|c|matches!(c,std::path::Component::Normal(part) if part.to_str().is_some_and(|s|s.chars().all(|c|c.is_ascii_alphanumeric() || c=='_')))) {
            return Err("Expected a relative asset name with normal path components".into());
        }
        let texture = manager.load_xnb_texture(&name)?;
        let filename = output.join(format!("{name}.png"));
        if let Some(parent) = filename.parent() {
            std::fs::create_dir_all(parent)?;
        }
        image::save_buffer(
            filename,
            &texture.pixels,
            texture.width,
            texture.height,
            image::ColorType::Rgba8,
        )?;
        println!("{name}: {}x{}", texture.width, texture.height);
    }
    Ok(())
}
