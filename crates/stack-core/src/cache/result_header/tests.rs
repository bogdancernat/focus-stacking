use std::io::Cursor;

use super::*;

fn raw_header(version: u32, frame_count: u32) -> RawHeader {
    RawHeader {
        magic: MAGIC,
        version,
        width: 4,
        height: 2,
        frame_count,
        ..RawHeader::zeroed()
    }
}

#[test]
fn a_header_reads_back_as_written() {
    let header = ResultHeader {
        size: ImageSize::new(4, 2),
        stacked_frames: vec![0, 2, 5],
        settings: StackSettings::default(),
    };
    let mut file = Vec::new();
    header.write_to(&mut file).expect("writing to memory");

    let (read, len) = ResultHeader::read_from(&mut Cursor::new(&file)).expect("a valid header");
    assert_eq!(read, header);
    assert_eq!(len, RAW_LEN + 3 * BYTES_PER_FRAME_INDEX);
    assert_eq!(len, file.len() as u64);
}

#[test]
fn a_first_version_header_stacked_every_frame() {
    let file = bytemuck::bytes_of(&raw_header(ALL_FRAMES_VERSION, 3)).to_vec();

    let (read, len) = ResultHeader::read_from(&mut Cursor::new(&file)).expect("a valid header");
    assert_eq!(read.stacked_frames, [0, 1, 2]);
    assert_eq!(len, RAW_LEN);
}

#[test]
fn frame_indices_out_of_order_are_rejected() {
    let mut file = bytemuck::bytes_of(&raw_header(FORMAT_VERSION, 2)).to_vec();
    file.extend_from_slice(bytemuck::cast_slice(&[3_u32, 1]));

    let read = ResultHeader::read_from(&mut Cursor::new(&file));
    assert!(matches!(read, Err(CacheError::UnknownFormat)));
}
