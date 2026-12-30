use terraria_asset_loader::xnb::XnbReader;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var("USERPROFILE")?;
    let bytes = std::fs::read(format!(
        "{root}/Desktop/Terraria/Content/Fonts/Mouse_Text.xnb"
    ))?;
    let payload = XnbReader::decompress_if_needed(&bytes)?;
    let (font, texture) = terraria_asset_loader::font::read_menu_font(&bytes)?;
    println!(
        "Decoded {} glyphs, line {}, texture {}x{}, A={:?}",
        font.glyphs.len(),
        font.line_spacing,
        texture.width,
        texture.height,
        font.glyphs.get(&'A').map(|g| (g.bounds, g.crop, g.kerning))
    );
    let mut offset = 0;
    fn seven(data: &[u8], offset: &mut usize) -> usize {
        let mut n = 0;
        for shift in (0..35).step_by(7) {
            let b = data[*offset];
            *offset += 1;
            n |= ((b & 127) as usize) << shift;
            if b < 128 {
                return n;
            }
        }
        n
    }
    let readers = seven(&payload, &mut offset);
    for _ in 0..readers {
        let len = seven(&payload, &mut offset);
        println!(
            "{}",
            String::from_utf8_lossy(&payload[offset..offset + len])
        );
        offset += len + 4;
    }
    println!(
        "shared={}, primary={}",
        seven(&payload, &mut offset),
        seven(&payload, &mut offset)
    );
    println!("offset={offset} bytes={:?}", &payload[offset..offset + 48]);
    let after = offset + 34 + 65536;
    println!(
        "after texture at {after}: {:?}",
        &payload[after..after + 90]
    );
    let next = after + 5 + 213 * 16;
    println!("after glyph rectangles: {:?}", &payload[next..next + 32]);
    let chars = next + 5 + 213 * 16;
    println!("after cropping: {:?}", &payload[chars..chars + 60]);
    Ok(())
}
