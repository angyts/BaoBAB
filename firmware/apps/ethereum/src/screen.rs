//! Persistent BIO display owner and wallet rendering.
use baobab_system_core::{display::{Color, Framebuffer, FRAME_BYTES}, display_service::DisplayService, softspi::SoftSpiTransport};
use crate::bio_spi::BioSpiIo;

use baobab_system_core::text::{draw_text, GlyphBitmap, GlyphSource, TextStyle};
use blitstr2::fonts;

// Same glyph adapter as the physically tested Welcome UI.
struct BlitstrGlyphs;

impl GlyphSource for BlitstrGlyphs {
    fn glyph(&self, ch: char, style: TextStyle) -> Option<GlyphBitmap> {
        let sprite = match style {
            TextStyle::Friendly => fonts::small_glyph(ch).or_else(|_| fonts::regular_glyph(ch)),
            TextStyle::Monospace => fonts::mono_glyph(ch),
        }
        .ok()?;

        let width = sprite.wide.min(16);
        let height = sprite.high.min(16);
        let mut rows = [0u16; 16];

        // blitstr2 stores each 16x16 glyph as eight u32 words, row-major,
        // with the least-significant bit of the first word at the top-left.
        for y in 0..height as usize {
            for x in 0..width as usize {
                let pixel_index = y * 16 + x;
                let word_index = pixel_index / 32;
                let bit_index = pixel_index % 32;
                if sprite.glyph.get(word_index).map(|word| *word & (1u32 << bit_index) != 0).unwrap_or(false) {
                    rows[y] |= 1u16 << (15 - x);
                }
            }
        }

        Some(GlyphBitmap {
            width,
            height,
            advance: sprite.wide.saturating_add(sprite.kern),
            rows,
        })
    }
}


pub type Screen = DisplayService<SoftSpiTransport<BioSpiIo>>;

pub fn init() -> Option<Screen> {
    let timer = ticktimer::Ticktimer::new().ok()?;
    match BioSpiIo::new(timer) {
        Ok(io) => Some(DisplayService::new(SoftSpiTransport::new(io))),
        Err(error) => { log::error!("[DISPLAY] BIO initialization failed: {:?}", error); None }
    }
}

pub fn show(owner: &mut Option<Screen>) -> bool { render(owner, None) }

pub fn render(owner: &mut Option<Screen>, selection: Option<usize>) -> bool {
    if owner.is_none() { return false; }
    // Keep the owner alive across requests to preserve refresh history.
    let mut frame = Framebuffer::default();
    let font = BlitstrGlyphs;
    draw_text(&mut frame, &font, 8, 8, "BaoBAB Ethereum", TextStyle::Friendly, 1);
    frame.fill_rect(8, 30, 234, 2, Color::Black);
    draw_text(&mut frame, &font, 8, 42, "SEPOLIA TESTNET", TextStyle::Monospace, 1);
    if let Some(selected) = selection {
        draw_text(&mut frame, &font, 8, 68, if selected == 0 { "> Option A" } else { "  Option A" }, TextStyle::Monospace, 1);
        draw_text(&mut frame, &font, 8, 94, if selected == 1 { "> Option B" } else { "  Option B" }, TextStyle::Monospace, 1);
    } else {
        draw_text(&mut frame, &font, 8, 68, "Display ready", TextStyle::Friendly, 1);
        draw_text(&mut frame, &font, 8, 94, "No wallet loaded", TextStyle::Friendly, 1);
    }
    let mut scratch = [0u8; FRAME_BYTES];
    // Do not block for the three-minute full-refresh cooldown during menu tests.
    if selection.is_some() && owner.as_ref().unwrap().controller().state() == baobab_system_core::epaper::ControllerState::Ready && owner.as_ref().unwrap().requires_full_refresh() { return false; }
    match owner.as_mut().unwrap().present(&frame, &mut scratch) {
        Ok(outcome) => { log::info!("Display: {:?}", outcome); true }
        Err(error) => { log::warn!("Display: {:?}", error); false }
    }
}

/// Render a bounded wallet page using the existing normal refresh policy.
/// Never log page contents: they may contain recovery words.
pub fn wallet_page(owner: &mut Option<Screen>, lines: &[&str]) -> bool {
    wallet_page_mode(owner, lines, false)
}

pub fn recovery_page(owner: &mut Option<Screen>, lines: &[&str]) -> bool {
    wallet_page_mode(owner, lines, true)
}

fn wallet_page_mode(owner: &mut Option<Screen>, lines: &[&str], interactive: bool) -> bool {
    use zeroize::Zeroize;
    if lines.len() > 6 { return false; }
    if owner.is_none() { return false; }
    let mut frame = Framebuffer::default();
    let font = BlitstrGlyphs;
    for (i, line) in lines.iter().enumerate() {
        draw_text(&mut frame, &font, 8, (5 + i * 19) as _, line, TextStyle::Monospace, 1);
    }
    let mut scratch = [0u8; FRAME_BYTES];
    let service = owner.as_mut().unwrap();
    let result = if interactive { service.present_interactive(&frame, &mut scratch) } else { service.present(&frame, &mut scratch) };
    // Only operation outcome, never frame or text contents.
    log::info!("[WALLET-DISPLAY] interactive={} result={:?}", interactive, result);
    let ok = result.is_ok();
    frame.zeroize();
    scratch.zeroize();
    ok
}

/// Use the existing trusted cleanup operation; never substitute a blank partial refresh.
pub fn wallet_clean(owner: &mut Option<Screen>) -> bool {
    let Some(screen) = owner.as_mut() else { return false; };
    let mut frame = Framebuffer::default();
    let mut scratch = [0u8; FRAME_BYTES];
    let mut readback = [0u8; FRAME_BYTES + 1];
    let result = screen.secure_clean(&mut frame, &mut scratch, &mut readback);
    log::info!("[WALLET-DISPLAY] secure cleanup result={:?}", result);
    result.is_ok()
}

 // Public receiving address only; no secret material in this frame.
 pub fn receive(owner: &mut Option<Screen>, address: &str) -> bool {
     use qrcodegen::{QrCode, QrCodeEcc};
     if address.len() != 42 || !address.starts_with("0x") || !address.as_bytes()[2..].iter().all(|b| b.is_ascii_hexdigit()) { return false; }
     let Some(service) = owner.as_mut() else { return false; };
     let payload = format!("ethereum:{}@11155111", address);
     let Ok(qr) = QrCode::encode_text(&payload, QrCodeEcc::Medium) else { return false; };
     let size = qr.size();
     let scale = 122 / (size + 8);
     if scale < 2 { return false; }
     let mut frame = Framebuffer::default();
     let origin = (122 - size * scale) / 2;
     for y in 0..size {
         for x in 0..size {
             if qr.get_module(x,y) {
                 frame.fill_rect(origin+x*scale,origin+y*scale,scale as u32,scale as u32,Color::Black);
             }
         }
     }
     let font = BlitstrGlyphs;
     draw_text(&mut frame,&font,124,5,"Receive ETH",TextStyle::Monospace,1);
     draw_text(&mut frame,&font,124,24,"SEPOLIA ONLY",TextStyle::Monospace,1);
     for (i,chunk) in address.as_bytes().chunks(11).enumerate() {
         let Ok(line) = core::str::from_utf8(chunk) else { return false; };
         draw_text(&mut frame,&font,124,(43+i*17) as _,line,TextStyle::Monospace,1);
     }
     let mut scratch = [0u8; FRAME_BYTES];
     match service.present_interactive(&frame,&mut scratch) {
         Ok(_) => true,
         Err(e) => { log::warn!("[RECEIVE] display failed: {:?}",e); false }
     }
 }

 /// Full recipient address, using the largest scale that fits all three rows.
 /// Fail closed if any glyph cannot be rendered.
 pub fn signing_address(owner: &mut Option<Screen>, address: &str) -> bool {
     if address.len()!=42 || !address.starts_with("0x") || !address.as_bytes()[2..].iter().all(|b| b.is_ascii_hexdigit()) { return false; }
     let Some(service)=owner.as_mut() else { return false; };
     let font=BlitstrGlyphs;
     let mut frame=Framebuffer::default();
     let mut scratch=[0u8;FRAME_BYTES];
     let mut max_width=0u32;
     let mut max_height=0u32;
     for chunk in address.as_bytes().chunks(11) {
         let mut width=0u32;
         for &ch in chunk {
             let Some(g)=font.glyph(ch as char,TextStyle::Monospace) else { return false; };
             width+=u32::from(g.advance.max(g.width));
             max_height=max_height.max(u32::from(g.height));
         }
         max_width=max_width.max(width);
     }
     let scale=if max_width*2<=234 && max_height*2<=21 {2} else {1};
     if max_width>234 || max_height>21 { return false; }
     draw_text(&mut frame,&font,8,2,"Verify recipient",TextStyle::Monospace,1);
     for (i,chunk) in address.as_bytes().chunks(11).enumerate() {
         let Ok(line)=core::str::from_utf8(chunk) else { return false; };
         if draw_text(&mut frame,&font,8,16+i as i32*21,line,TextStyle::Monospace,scale)!=line.len() as u16 { return false; }
     }
     frame.fill_rect(8,101,234,1,Color::Black);
     draw_text(&mut frame,&font,8,105,"UL prev UR next / SEL hold",TextStyle::Monospace,1);
     service.present_interactive(&frame,&mut scratch).is_ok()
 }

 pub fn signing_page(owner:&mut Option<Screen>,lines:&[&str],footer:&str)->bool {
     if lines.len()>6 {return false;}
     let Some(service)=owner.as_mut() else {return false;};
     let mut frame=Framebuffer::default();
     let font=BlitstrGlyphs;
     for (i,line) in lines.iter().enumerate() {
         if draw_text(&mut frame,&font,8,2+i as i32*16,line,TextStyle::Monospace,1)!=line.chars().count() as u16 {return false;}
     }
     frame.fill_rect(8,101,234,1,Color::Black);
     if draw_text(&mut frame,&font,8,105,footer,TextStyle::Monospace,1)!=footer.chars().count() as u16 {return false;}
     service.present_interactive(&frame,&mut [0u8;FRAME_BYTES]).is_ok()
 }
 pub fn signing_hold(owner:&mut Option<Screen>,step:u32,stage:u8,total:u8)->bool {
     let Some(service)=owner.as_mut() else {return false;};
     let mut frame=Framebuffer::default();
     let font=BlitstrGlyphs;
     let heading=if total==2 {if stage==1 {"Unlimited approval 1/2"}else{"Unlimited approval 2/2"}}else{"Authorize transaction"};
     draw_text(&mut frame,&font,8,4,heading,TextStyle::Monospace,1);
     draw_text(&mut frame,&font,8,25,"Hold UL + UR",TextStyle::Monospace,1);
     frame.fill_rect(8,49,234,20,Color::Black);
     frame.fill_rect(9,50,232,18,Color::White);
     if step>0 {frame.fill_rect(9,50,232*step.min(4)/4,18,Color::Black);}
     let label=["0 / 1 second","0.25 / 1 second","0.5 / 1 second","0.75 / 1 second","1 / 1 second"][step.min(4) as usize];
     draw_text(&mut frame,&font,8,77,label,TextStyle::Monospace,1);
     frame.fill_rect(8,101,234,1,Color::Black);
     draw_text(&mut frame,&font,8,105,"Hold SELECT: cancel",TextStyle::Monospace,1);
     service.present_interactive(&frame,&mut [0u8;FRAME_BYTES]).is_ok()
 }


// Compact public launcher renderer. Placeholder line-art assets are deliberately
// separate from wallet review; no additional font or graphics dependency.
pub fn welcome_frame(owner: &mut Option<Screen>, anim: &crate::WelcomeAnimation, fruit: bool, caption: &str) -> bool {
    let Some(service) = owner.as_mut() else { return false; };
    let mut frame = Framebuffer::default();
    let font = BlitstrGlyphs;
    draw_text(&mut frame, &font, 8, 4, "BaoBAB", TextStyle::Friendly, 1);
    draw_sprite(&mut frame, 145, 7, sprites::TREE);
    let pose_y = match anim.pose {
        crate::ElephantPose::Jump => 18,
        crate::ElephantPose::Sit => 38,
        crate::ElephantPose::Wave => 26,
        crate::ElephantPose::Sleep => 38,
        _ => if anim.pose == crate::ElephantPose::WalkB { 27 } else { 30 },
    };
    let wobble = if anim.pose == crate::ElephantPose::WalkB { 2 } else { 0 };
    let seated = matches!(anim.pose, crate::ElephantPose::Sit | crate::ElephantPose::Sleep);
    let sprite = if seated { SEATED_ELEPHANT } else { sprites::ELEPHANT };
    draw_sprite_facing(&mut frame, anim.x, if seated { 46 } else { pose_y + wobble }, sprite, anim.direction < 0);
    if fruit { draw_sprite(&mut frame, 115, 77, sprites::FRUIT); }
    draw_text(&mut frame, &font, 8, 105, caption, TextStyle::Monospace, 1);
    let result = service.present_interactive(&frame, &mut [0u8; FRAME_BYTES]);
    if result.is_err() { log::warn!("[PUBLIC-DISPLAY] welcome pose={:?} result={:?}", anim.pose, result); } else { log::debug!("[PUBLIC-DISPLAY] welcome pose={:?} result={:?}", anim.pose, result); }
    result.is_ok()
}

pub fn launcher_page(owner: &mut Option<Screen>, apps: bool) -> bool {
    launcher_scene(owner, apps, 16, 30, true, "Hold UL + UR: apps")
}

pub fn launcher_scene(owner: &mut Option<Screen>, apps: bool, elephant_x: i32, elephant_y: i32, fruit: bool, caption: &str) -> bool {
    let Some(service) = owner.as_mut() else { return false; };
    let mut frame = Framebuffer::default();
    let font = BlitstrGlyphs;
    draw_text(&mut frame, &font, 8, 4, "BaoBAB", TextStyle::Friendly, 1);
    if apps {
        // Ethereum diamond, drawn with short horizontal runs.
        for y in 0i32..24 {
            let w = (y / 2 + 1) as u32;
            frame.fill_rect(125 - w as i32, 24 + y, 2 * w, 1, Color::Black);
            frame.fill_rect(125 - w as i32, 73 - y, 2 * w, 1, Color::Black);
        }
        frame.fill_rect(113, 48, 24, 2, Color::White);
        draw_text(&mut frame, &font, 91, 80, "Ethereum", TextStyle::Friendly, 1);
        draw_text(&mut frame, &font, 8, 105, "SELECT: open", TextStyle::Monospace, 1);
    } else {
        draw_sprite(&mut frame, 145, 7, sprites::TREE);
        draw_sprite(&mut frame, elephant_x, elephant_y, sprites::ELEPHANT);
        if fruit { draw_sprite(&mut frame, 115, 77, sprites::FRUIT); }
        draw_text(&mut frame, &font, 8, 105, caption, TextStyle::Monospace, 1);
    }
    { let result = service.present_interactive(&frame, &mut [0u8; FRAME_BYTES]); if result.is_err() { log::warn!("[PUBLIC-DISPLAY] {:?}", result); } else { log::debug!("[PUBLIC-DISPLAY] {:?}", result); } result.is_ok() }
}

#[path = "sprites.rs"]
mod sprites;

// Packed MSB-first artwork; white pixels are transparent.
fn draw_sprite(frame: &mut Framebuffer, x: i32, y: i32, sprite: (usize, usize, &[u8])) {
    draw_sprite_facing(frame, x, y, sprite, false);
}

fn draw_sprite_facing(frame: &mut Framebuffer, x: i32, y: i32, sprite: (usize, usize, &[u8]), mirror: bool) {
    let (width, height, bytes) = sprite;
    for row in 0..height {
        for col in 0..width {
            if bytes[row * (width / 8) + col / 8] & (0x80 >> (col % 8)) != 0 {
                frame.fill_rect(x + (if mirror { width - 1 - col } else { col }) as i32, y + row as i32, 1, 1, Color::Black);
            }
        }
    }
}

// Dense two-by-two public menu; no extra font or bitmap dependencies.
pub fn ethereum_menu(owner: &mut Option<Screen>, selected: usize) -> bool {
    let Some(service) = owner.as_mut() else { return false; };
    let mut frame = Framebuffer::default();
    let font = BlitstrGlyphs;
    for (i, label) in ["Wallet", "Receive", "Settings", "Exit"].iter().enumerate() {
        let x = 3 + (i % 2) as i32 * 125;
        let y = 3 + (i / 2) as i32 * 60;
        let b = if i == selected { 3 } else { 1 };
        frame.fill_rect(x,y,119,56,Color::Black);
        frame.fill_rect(x+b,y+b,(119-2*b) as u32,(56-2*b) as u32,Color::White);
        let ink = Color::Black;
        let white = Color::White;
        let ix=x+9; let iy=y+9;
        match i {
            0 => {
                frame.fill_rect(ix,iy+5,40,32,ink);
                frame.fill_rect(ix+2,iy+7,36,28,white);
                frame.fill_rect(ix+25,iy+15,15,13,ink);
                frame.fill_rect(ix+29,iy+19,3,3,white);
            }
            1 => {
                for (dx,dy) in [(0,0),(22,0),(0,22)] {
                    frame.fill_rect(ix+dx,iy+dy,16,16,ink);
                    frame.fill_rect(ix+dx+3,iy+dy+3,10,10,white);
                    frame.fill_rect(ix+dx+6,iy+dy+6,4,4,ink);
                }
                frame.fill_rect(ix+23,iy+23,6,15,ink);
                frame.fill_rect(ix+32,iy+29,6,9,ink);
            }
            2 => {
                frame.fill_rect(ix+10,iy,18,38,ink);
                frame.fill_rect(ix,iy+10,38,18,ink);
                frame.fill_rect(ix+5,iy+5,28,28,ink);
                frame.fill_rect(ix+13,iy+13,12,12,white);
            }
            _ => {
                frame.fill_rect(ix,iy,25,38,ink);
                frame.fill_rect(ix+2,iy+2,21,34,white);
                frame.fill_rect(ix+15,iy+17,23,4,ink);
                for n in 0i32..9 {
                    frame.fill_rect(ix+29+n,iy+10+n,1,(19-2*n) as u32,ink);
                }
            }
        }
        draw_text(&mut frame,&font,x+53,y+20,label,TextStyle::Friendly,1);
    }
    { let result = service.present_interactive(&frame, &mut [0u8; FRAME_BYTES]); if result.is_err() { log::warn!("[PUBLIC-DISPLAY] {:?}", result); } else { log::debug!("[PUBLIC-DISPLAY] {:?}", result); } result.is_ok() }
}

// Owner-approved seated elephant, 72x56 MSB-first monochrome.
const SEATED_ELEPHANT: (usize, usize, &[u8]) = (72, 56, &[
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x01, 0xfe, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x0f, 0xff, 0xc0, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x1f, 0x87, 0xe0, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x7c, 0x00, 0xf0, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0xf0, 0x00, 0x38, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x01, 0xc0, 0x0e, 0x1c, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x03, 0x80, 0x3f, 0x8c, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x03, 0x00, 0x63, 0xce, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x07, 0x00, 0xc3, 0xe6, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x0e, 0x00, 0x83, 0xe7, 0x00, 0x1e,
    0x00, 0x00, 0x00, 0x0e, 0x01, 0x80, 0x23, 0x00, 0x3f,
    0x00, 0x00, 0x00, 0x0c, 0x01, 0x80, 0x23, 0x80, 0x73,
    0x00, 0x00, 0x00, 0x1c, 0x01, 0x80, 0x61, 0x80, 0xe7,
    0x00, 0x00, 0x00, 0x3c, 0x00, 0x80, 0x41, 0xc1, 0xc6,
    0x00, 0x00, 0x01, 0xfc, 0x00, 0xc0, 0xc0, 0xc7, 0x8c,
    0x00, 0x00, 0x03, 0xfc, 0x00, 0x7f, 0x80, 0xfe, 0x1c,
    0x00, 0x00, 0x0f, 0x8c, 0x00, 0x1e, 0x00, 0x7c, 0x78,
    0x00, 0x00, 0x1e, 0x0e, 0x00, 0x00, 0x00, 0x78, 0xe0,
    0x00, 0x00, 0x3c, 0x0e, 0x00, 0x00, 0x40, 0x39, 0xc0,
    0x00, 0x00, 0x70, 0x06, 0x00, 0x01, 0xe0, 0x1f, 0x80,
    0x00, 0x00, 0xe0, 0x07, 0x00, 0x03, 0xf0, 0x0f, 0x00,
    0x00, 0x00, 0xe0, 0x03, 0x00, 0x03, 0x38, 0x1f, 0x00,
    0x00, 0x01, 0xc0, 0x03, 0x80, 0x03, 0x1c, 0x73, 0x80,
    0x00, 0x03, 0x80, 0x01, 0x80, 0x07, 0x0e, 0x01, 0x80,
    0x00, 0x03, 0x00, 0x01, 0xc0, 0x06, 0x07, 0x07, 0xc0,
    0x00, 0x07, 0x00, 0x00, 0xe0, 0x0e, 0x03, 0x0c, 0xe0,
    0x00, 0x06, 0x00, 0x00, 0x70, 0x1c, 0x03, 0x80, 0x60,
    0x00, 0x0e, 0x00, 0x00, 0x3c, 0x38, 0x01, 0xc3, 0x70,
    0x00, 0x0c, 0x00, 0x00, 0x1f, 0xfc, 0x00, 0xe7, 0x30,
    0x00, 0x1c, 0x00, 0x00, 0x07, 0xcc, 0x00, 0x60, 0x30,
    0x00, 0x18, 0x00, 0x00, 0x00, 0x0e, 0x00, 0x70, 0xf8,
    0x00, 0x18, 0x00, 0x00, 0x00, 0x06, 0x00, 0x31, 0xb8,
    0x00, 0x30, 0x00, 0x00, 0x00, 0x07, 0x00, 0x39, 0x38,
    0x00, 0x30, 0x00, 0x00, 0x00, 0x43, 0x80, 0x18, 0x38,
    0x00, 0x70, 0x00, 0x00, 0x40, 0x61, 0x80, 0x18, 0x70,
    0x00, 0x70, 0x00, 0x00, 0x60, 0x71, 0xc0, 0x1f, 0xf0,
    0x00, 0x60, 0x00, 0x00, 0x60, 0x30, 0xe0, 0x0f, 0xe0,
    0x60, 0x60, 0x03, 0xf8, 0x30, 0x38, 0x60, 0x03, 0x00,
    0xf8, 0x60, 0x0f, 0xfe, 0x30, 0x18, 0x70, 0x00, 0x00,
    0x18, 0x60, 0x1e, 0x07, 0x38, 0x1c, 0x38, 0x00, 0x00,
    0x0c, 0x60, 0x38, 0x03, 0x98, 0x0c, 0x18, 0x00, 0x00,
    0x0c, 0x60, 0x70, 0x01, 0x98, 0x0e, 0x1c, 0x00, 0x00,
    0x0c, 0x60, 0xe0, 0x00, 0xdc, 0x06, 0x0c, 0x00, 0x00,
    0x0c, 0x60, 0xc0, 0x00, 0xec, 0x07, 0x0e, 0x00, 0x00,
    0x0c, 0x60, 0x00, 0x01, 0xfc, 0x03, 0x06, 0x00, 0x00,
    0x0e, 0x60, 0x00, 0x01, 0xfe, 0x03, 0x07, 0x00, 0x00,
    0x07, 0x70, 0x00, 0x00, 0x1e, 0x01, 0x83, 0x00, 0x00,
    0x03, 0xf0, 0x00, 0x00, 0x0e, 0x01, 0x9b, 0x80, 0x00,
    0x01, 0xf8, 0x00, 0x00, 0x8e, 0x01, 0x99, 0x80, 0x00,
    0x00, 0x38, 0x00, 0x08, 0x8e, 0x24, 0xdf, 0x80, 0x00,
    0x00, 0x1c, 0x00, 0x08, 0x9e, 0x34, 0xff, 0x00, 0x00,
    0x00, 0x0f, 0x00, 0x08, 0x9f, 0xb7, 0xf0, 0x00, 0x00,
    0x00, 0x07, 0xf0, 0x7f, 0xff, 0xff, 0x80, 0x00, 0x00,
    0x00, 0x01, 0xff, 0xff, 0xf3, 0xfc, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x3f, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00,
]);
