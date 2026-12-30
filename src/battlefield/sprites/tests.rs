use super::*;
use crate::assets::MemoryAssets;

#[test]
fn pixel_pairs_preserve_signed_coordinates_and_require_exact_size() {
    let mut pack = MemoryAssets::default();
    let name = "sprites/test.bin";
    let missing = pixel_pairs::<2>(&pack, name).unwrap_err().to_string();
    assert!(missing.contains(name) && missing.contains("openburseg-extractor"));
    let bytes = [300i16, -7, -301, 5]
        .into_iter()
        .flat_map(i16::to_be_bytes)
        .collect();
    pack.insert(format!("battlefield/{name}"), bytes).unwrap();
    assert_eq!(
        pixel_pairs::<2>(&pack, name).unwrap(),
        [(300, -7), (-301, 5)]
    );
    assert!(pixel_pairs::<1>(&pack, name).is_err());
    assert!(pixel_pairs::<3>(&pack, name).is_err());
}
