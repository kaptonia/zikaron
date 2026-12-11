use std::path::Path;

use crate::zlibx;

pub const STRIP: [u8; 3] = [0xf7, 0xe9, 0xcf];

pub const PAPER: [u8; 3] = [0xff, 0xff, 0xff];

pub const DIALOG: (u32, u32) = (493, 312);

pub const BANNER: (u32, u32) = (493, 58);

pub const DIALOG_STRIP: u32 = 164;

pub const DIALOG_ICON: u32 = 128;

pub const BANNER_ICON: u32 = 48;

pub const BANNER_MARGIN: u32 = 10;

const PNG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn be(b: &[u8], i: usize) -> Option<u32> {
    b.get(i..i.checked_add(4)?).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = i16::from(a) + i16::from(b) - i16::from(c);
    let (pa, pb, pc) = ((p - i16::from(a)).abs(), (p - i16::from(b)).abs(), (p - i16::from(c)).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

pub fn decode(png: &[u8]) -> Result<Picture, String> {
    if png.get(..8) != Some(&PNG[..]) {
        return Err("not a PNG".into());
    }
    let mut at = 8usize;
    let mut head: Option<(u32, u32)> = None;
    let mut data = Vec::new();
    loop {
        let len = be(png, at).ok_or("the PNG ends before its last chunk")? as usize;
        let kind = png.get(at + 4..at + 8).ok_or("the PNG ends inside a chunk")?;
        let body = png.get(at + 8..at + 8 + len).ok_or("a PNG chunk runs past the end")?;
        match kind {
            b"IHDR" => {
                if body.len() != 13 {
                    return Err("a broken PNG header".into());
                }
                if body[8] != 8 || body[9] != 6 || body[12] != 0 {
                    return Err(format!("a PNG of depth {} and colour type {} with interlace {}; only 8-bit RGBA without interlace is read", body[8], body[9], body[12]));
                }
                head = Some((be(body, 0).unwrap_or(0), be(body, 4).unwrap_or(0)));
            }
            b"IDAT" => data.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        at += 12 + len;
    }
    let (width, height) = head.ok_or("a PNG without a header")?;
    if width == 0 || height == 0 || width > 4096 || height > 4096 {
        return Err(format!("a PNG of {width}x{height}"));
    }
    let stride = width as usize * 4;
    let raw = zlibx::inflate_zlib(&data, (stride + 1) * height as usize).ok_or("the PNG's pixels do not inflate")?;
    if raw.len() != (stride + 1) * height as usize {
        return Err("the PNG's pixels are not the size its header says".into());
    }
    let mut rgba = vec![0u8; stride * height as usize];
    for y in 0..height as usize {
        let filter = raw[y * (stride + 1)];
        let line = &raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)];
        for x in 0..stride {
            let a = if x >= 4 { rgba[y * stride + x - 4] } else { 0 };
            let b = if y > 0 { rgba[(y - 1) * stride + x] } else { 0 };
            let c = if x >= 4 && y > 0 { rgba[(y - 1) * stride + x - 4] } else { 0 };
            let v = line[x];
            rgba[y * stride + x] = match filter {
                0 => v,
                1 => v.wrapping_add(a),
                2 => v.wrapping_add(b),
                3 => v.wrapping_add(((u16::from(a) + u16::from(b)) / 2) as u8),
                4 => v.wrapping_add(paeth(a, b, c)),
                f => return Err(format!("PNG filter {f}")),
            };
        }
    }
    Ok(Picture { width, height, rgba })
}

pub struct Canvas {
    width: u32,
    height: u32,
    rgb: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32, fill: [u8; 3]) -> Canvas {
        Canvas { width, height, rgb: fill.repeat(width as usize * height as usize) }
    }

    pub fn fill(&mut self, x0: u32, y0: u32, w: u32, h: u32, colour: [u8; 3]) {
        for y in y0..(y0 + h).min(self.height) {
            for x in x0..(x0 + w).min(self.width) {
                let i = (y as usize * self.width as usize + x as usize) * 3;
                self.rgb[i..i + 3].copy_from_slice(&colour);
            }
        }
    }

    pub fn lay(&mut self, p: &Picture, x0: u32, y0: u32) {
        for y in 0..p.height {
            for x in 0..p.width {
                let (cx, cy) = (x0 + x, y0 + y);
                if cx >= self.width || cy >= self.height {
                    continue;
                }
                let s = (y as usize * p.width as usize + x as usize) * 4;
                let d = (cy as usize * self.width as usize + cx as usize) * 3;
                let alpha = u16::from(p.rgba[s + 3]);
                for k in 0..3 {
                    let over = u16::from(p.rgba[s + k]) * alpha + u16::from(self.rgb[d + k]) * (255 - alpha);
                    self.rgb[d + k] = ((over + 127) / 255) as u8;
                }
            }
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let i = (y as usize * self.width as usize + x as usize) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }

    pub fn bmp(&self) -> Vec<u8> {
        let row = (self.width as usize * 3).div_ceil(4) * 4;
        let pixels = row * self.height as usize;
        let size = 54 + pixels;
        let mut out = Vec::with_capacity(size);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&(size as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&(self.width as i32).to_le_bytes());
        out.extend_from_slice(&(self.height as i32).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&24u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(pixels as u32).to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&2835i32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for y in (0..self.height as usize).rev() {
            let start = out.len();
            for x in 0..self.width as usize {
                let i = (y * self.width as usize + x) * 3;
                out.extend_from_slice(&[self.rgb[i + 2], self.rgb[i + 1], self.rgb[i]]);
            }
            out.resize(start + row, 0);
        }
        out
    }
}

pub fn bmp_side(b: &[u8]) -> Option<(u32, u32, u16)> {
    if b.get(..2) != Some(b"BM".as_slice()) {
        return None;
    }
    let le = |i: usize| b.get(i..i + 4).map(|s| i32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    let depth = b.get(28..30).map(|s| u16::from_le_bytes([s[0], s[1]]))?;
    Some((le(18)?.unsigned_abs(), le(22)?.unsigned_abs(), depth))
}

fn icon_of(dir: &Path, side: u32) -> Result<Picture, String> {
    let at = dir.join(format!("{side}.png"));
    let bytes = std::fs::read(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    let p = decode(&bytes).map_err(|e| format!("{}: {e}", at.display()))?;
    if (p.width, p.height) != (side, side) {
        return Err(format!("{}: {}x{} is not {side}x{side}", at.display(), p.width, p.height));
    }
    Ok(p)
}

pub fn dialog(icons: &Path) -> Result<Canvas, String> {
    let icon = icon_of(icons, DIALOG_ICON)?;
    let mut c = Canvas::new(DIALOG.0, DIALOG.1, PAPER);
    c.fill(0, 0, DIALOG_STRIP, DIALOG.1, STRIP);
    c.lay(&icon, (DIALOG_STRIP - DIALOG_ICON) / 2, (DIALOG.1 - DIALOG_ICON) / 2);
    Ok(c)
}

pub fn banner(icons: &Path) -> Result<Canvas, String> {
    let icon = icon_of(icons, BANNER_ICON)?;
    let mut c = Canvas::new(BANNER.0, BANNER.1, PAPER);
    c.lay(&icon, BANNER.0 - BANNER_ICON - BANNER_MARGIN, (BANNER.1 - BANNER_ICON) / 2);
    Ok(c)
}

pub fn wizard(icons: &Path) -> Result<(Vec<u8>, Vec<u8>), String> {
    Ok((dialog(icons)?.bmp(), banner(icons)?.bmp()))
}
