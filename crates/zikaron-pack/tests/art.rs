use std::path::PathBuf;
use zikaron_pack::art::{self, Canvas};
use zikaron_pack::windows as w;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn icons() -> PathBuf {
    root().join(w::ICONS)
}

#[test]
fn the_icons_are_read_to_their_pixels() {
    for side in [art::DIALOG_ICON, art::BANNER_ICON] {
        let bytes = std::fs::read(icons().join(format!("{side}.png"))).expect("icon");
        let p = art::decode(&bytes).expect("decoded");
        assert_eq!((p.width, p.height, p.rgba.len()), (side, side, (side * side * 4) as usize));
        let middle = ((side / 2 * side + side / 2) * 4) as usize;
        assert_eq!(p.rgba[middle + 3], 255, "the middle of the icon is opaque");
        assert!(p.rgba.chunks_exact(4).any(|px| px[3] == 0), "the icon's corners are clear");
    }
}

#[test]
fn a_png_the_reader_cannot_take_is_refused_by_name() {
    let good = std::fs::read(icons().join("48.png")).expect("icon");
    assert!(art::decode(b"not a picture").is_err());
    assert!(art::decode(&good[..good.len() / 2]).is_err(), "a cut PNG");
    let mut rgb = good.clone();
    rgb[25] = 2;
    assert!(art::decode(&rgb).is_err_and(|e| e.contains("colour type 2")));
    let mut interlaced = good.clone();
    interlaced[28] = 1;
    assert!(art::decode(&interlaced).is_err_and(|e| e.contains("interlace 1")));
}

#[test]
fn the_wizard_pictures_have_the_sizes_wix_asks_for_and_come_out_the_same_each_time() {
    let (dialog, banner) = art::wizard(&icons()).expect("pictures");
    assert_eq!(art::bmp_side(&dialog), Some((art::DIALOG.0, art::DIALOG.1, 24)));
    assert_eq!(art::bmp_side(&banner), Some((art::BANNER.0, art::BANNER.1, 24)));
    assert_eq!((art::DIALOG, art::BANNER), ((493, 312), (493, 58)));
    let row = |w: u32| (w as usize * 3).div_ceil(4) * 4;
    assert_eq!(dialog.len(), 54 + row(493) * 312);
    assert_eq!(banner.len(), 54 + row(493) * 58);
    assert_eq!(art::wizard(&icons()).expect("again"), (dialog, banner));
}

#[test]
fn the_dialog_picture_is_a_coloured_strip_with_the_icon_and_the_banner_is_white_with_the_icon_on_the_right() {
    let d = art::dialog(&icons()).expect("dialog");
    assert_eq!(d.pixel(2, 2), art::STRIP);
    assert_eq!(d.pixel(art::DIALOG_STRIP - 1, art::DIALOG.1 - 1), art::STRIP);
    assert_eq!(d.pixel(art::DIALOG_STRIP, 2), art::PAPER, "the text side stays white");
    assert_eq!(d.pixel(art::DIALOG.0 - 1, art::DIALOG.1 / 2), art::PAPER);
    let (cx, cy) = (art::DIALOG_STRIP / 2, art::DIALOG.1 / 2);
    assert_ne!(d.pixel(cx, cy), art::STRIP, "the icon sits in the middle of the strip");
    let b = art::banner(&icons()).expect("banner");
    assert_eq!(b.pixel(2, 2), art::PAPER);
    assert_eq!(b.pixel(art::BANNER.0 / 2, art::BANNER.1 / 2), art::PAPER, "the title side stays white");
    let ix = art::BANNER.0 - art::BANNER_MARGIN - art::BANNER_ICON / 2;
    assert_ne!(b.pixel(ix, art::BANNER.1 / 2), art::PAPER, "the icon sits at the right");
}

#[test]
fn the_strip_colour_is_the_icons_own_card() {
    let bytes = std::fs::read(icons().join(format!("{}.png", art::DIALOG_ICON))).expect("icon");
    let p = art::decode(&bytes).expect("decoded");
    let at = ((20 * p.width + 20) * 4) as usize;
    assert_eq!(&p.rgba[at..at + 3], &art::STRIP[..]);
}

#[test]
fn a_picture_laid_on_the_canvas_is_blended_by_its_alpha_and_cut_at_the_edge() {
    let mut c = Canvas::new(3, 1, [0, 0, 0]);
    let p = art::Picture { width: 3, height: 1, rgba: vec![255, 255, 255, 255, 255, 255, 255, 0, 255, 255, 255, 128] };
    c.lay(&p, 0, 0);
    assert_eq!((c.pixel(0, 0), c.pixel(1, 0), c.pixel(2, 0)), ([255, 255, 255], [0, 0, 0], [128, 128, 128]));
    c.lay(&p, 2, 0);
    assert_eq!(c.pixel(2, 0), [255, 255, 255]);
    let bmp = c.bmp();
    assert_eq!(art::bmp_side(&bmp), Some((3, 1, 24)));
    assert_eq!(&bmp[54..], &[255, 255, 255, 0, 0, 0, 255, 255, 255, 0, 0, 0], "rows are blue-green-red and padded to four bytes");
}
