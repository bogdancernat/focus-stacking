//! Tests for the exported metadata: its fractions, and a TIFF read back with the
//! crate's own reader.

use std::io::Cursor;

use tiff::encoder::colortype::RGB16;

use super::*;
use crate::grouping::{CaptureTime, DriveMode, ShotNumber};
use crate::raster::Orientation;
use crate::tiff_tags::{Ifd, TiffReader};

fn fraction(rational: Option<Rational>) -> Option<(u32, u32)> {
    rational.map(|rational| (rational.n, rational.d))
}

#[test]
fn exposures_are_exact_fractions_of_a_second() {
    let exposure = |seconds: f64| fraction(exposure_rational(Duration::from_secs_f64(seconds)));
    assert_eq!(exposure(1.0 / 320.0), Some((1, 320)));
    assert_eq!(exposure(1.0 / 8000.0), Some((1, 8000)));
    assert_eq!(exposure(2.5), Some((5, 2)));
    // Too long for nanoseconds in 32 bits.
    assert_eq!(exposure(30.0), Some((30, 1)));
    assert_eq!(exposure(0.0), None);
}

#[test]
fn f_numbers_and_focal_lengths_are_in_tenths() {
    assert_eq!(fraction(tenths(2.8)), Some((28, 10)));
    assert_eq!(fraction(tenths(60.0)), Some((600, 10)));
    assert_eq!(fraction(tenths(0.0)), None);
    assert_eq!(fraction(tenths(f64::NAN)), None);
}

fn capture(lens: &str) -> CaptureInfo {
    CaptureInfo {
        capture_time: CaptureTime {
            year: 2026,
            month: 11,
            day: 15,
            hour: 9,
            minute: 41,
            second: 7,
        },
        exposure_time: Some(Duration::from_secs_f64(1.0 / 320.0)),
        f_number: Some(5.6),
        iso: Some(200),
        drive_mode: DriveMode::FocusBracket {
            shot: ShotNumber(10),
        },
        make: Some("OM Digital Solutions".to_owned()),
        model: Some("E-M1MarkIII".to_owned()),
        lens: Some(lens.to_owned()),
        focal_length_mm: Some(60.0),
        orientation: Orientation::TurnedLeft,
    }
}

/// A 1×1 TIFF carrying the metadata of `capture`, as `write_tiff` lays it out.
fn tiff_with(capture: &CaptureInfo) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let mut tiff = TiffEncoder::new(&mut bytes).expect("an in-memory writer");
    let exif_ifd = write_exif_ifd(&mut tiff, capture).expect("valid Exif tags");
    let mut image = tiff.new_image::<RGB16>(1, 1).expect("a 1×1 image");
    write_software(image.encoder()).expect("a valid Software tag");
    write_camera_tags(image.encoder(), capture, exif_ifd).expect("valid camera tags");
    image.write_data(&[0, 0, 0]).expect("one pixel");
    bytes.into_inner()
}

fn text(tiff: &mut TiffReader<Cursor<Vec<u8>>>, ifd: &Ifd, tag: u16) -> Option<String> {
    let entry = ifd.entry(tag)?;
    Some(tiff.read_ascii(entry).expect("an ASCII tag"))
}

fn first_rational(tiff: &mut TiffReader<Cursor<Vec<u8>>>, ifd: &Ifd, tag: u16) -> (u32, u32) {
    let entry = ifd.entry(tag).expect("the tag is written");
    let rational = tiff.read_rationals(entry).expect("a RATIONAL tag")[0];
    (rational.numerator, rational.denominator)
}

#[test]
fn the_exported_tiff_carries_the_capture_metadata() {
    let bytes = tiff_with(&capture("OLYMPUS M.60mm F2.8 Macro"));
    let mut tiff = TiffReader::new(Cursor::new(bytes)).expect("a TIFF header");
    let ifd0 = tiff.read_first_ifd().expect("an image IFD");

    let software = format!("{} {}", crate::APP_NAME, crate::VERSION);
    assert_eq!(text(&mut tiff, &ifd0, 0x0131), Some(software));
    assert_eq!(
        text(&mut tiff, &ifd0, 0x010F).as_deref(),
        Some("OM Digital Solutions")
    );
    assert_eq!(
        text(&mut tiff, &ifd0, 0x0110).as_deref(),
        Some("E-M1MarkIII")
    );
    assert_eq!(
        text(&mut tiff, &ifd0, 0x0132).as_deref(),
        Some("2026:11:15 09:41:07")
    );
    let orientation = ifd0.entry(0x0112).expect("an Orientation tag");
    assert_eq!(tiff.read_u16s(orientation).expect("a SHORT tag"), [6]);

    let exif_entry = ifd0.entry(0x8769).expect("an Exif IFD pointer");
    let exif = tiff.read_sub_ifd(exif_entry).expect("an Exif IFD");
    assert_eq!(
        text(&mut tiff, &exif, 0x9003).as_deref(),
        Some("2026:11:15 09:41:07")
    );
    assert_eq!(
        text(&mut tiff, &exif, 0xA434).as_deref(),
        Some("OLYMPUS M.60mm F2.8 Macro")
    );
    assert_eq!(first_rational(&mut tiff, &exif, 0x829A), (1, 320));
    assert_eq!(first_rational(&mut tiff, &exif, 0x829D), (56, 10));
    assert_eq!(first_rational(&mut tiff, &exif, 0x920A), (600, 10));
    let iso = exif.entry(0x8827).expect("an ISO tag");
    assert_eq!(tiff.read_u16s(iso).expect("a SHORT tag"), [200]);
}

#[test]
fn a_non_ascii_lens_is_left_out() {
    let bytes = tiff_with(&capture("Objektiv für Makro"));
    let mut tiff = TiffReader::new(Cursor::new(bytes)).expect("a TIFF header");
    let ifd0 = tiff.read_first_ifd().expect("an image IFD");
    let exif_entry = ifd0.entry(0x8769).expect("an Exif IFD pointer");
    let exif = tiff.read_sub_ifd(exif_entry).expect("an Exif IFD");
    assert!(exif.entry(0xA434).is_none());
    assert!(exif.entry(0x9003).is_some());
}
