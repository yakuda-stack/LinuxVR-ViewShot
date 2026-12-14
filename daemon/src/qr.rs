use image::{imageops::FilterType, GrayImage};
use std::path::Path;

fn decode(img: &GrayImage, found: &mut Vec<String>) {
    let mut prepared = rqrr::PreparedImage::prepare(img.clone());
    for grid in prepared.detect_grids() {
        if let Ok((_meta, text)) = grid.decode() {
            if !text.is_empty() && !found.contains(&text) {
                found.push(text);
            }
        }
    }
}

pub fn find_codes_in(image: &image::DynamicImage) -> Vec<String> {
    let gray = image.to_luma8();
    let mut found = Vec::new();
    decode(&gray, &mut found);
    if found.is_empty() {
        let bigger = image::imageops::resize(&gray, gray.width() * 2, gray.height() * 2, FilterType::CatmullRom);
        decode(&bigger, &mut found);
    }
    found
}

pub fn find_codes(path: &Path) -> Vec<String> {
    image::open(path).map(|img| find_codes_in(&img)).unwrap_or_default()
}

pub fn is_link(text: &str) -> bool {
    let low = text.to_lowercase();
    low.starts_with("http://") || low.starts_with("https://") || low.starts_with("www.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_qr_code_and_links() {
        let img = image::load_from_memory(include_bytes!("../testdata/qr.png")).unwrap();
        assert_eq!(find_codes_in(&img), vec!["https://vrchat.com/home/world/test".to_string()]);
        let small = img.resize(img.width() / 2, img.height() / 2, FilterType::Triangle);
        assert_eq!(find_codes_in(&small).len(), 1);
        let empty = image::DynamicImage::new_luma8(200, 200);
        assert!(find_codes_in(&empty).is_empty());
        assert!(find_codes(Path::new("/does/not/exist.png")).is_empty());
        assert!(is_link("HTTPS://x.y") && is_link("www.a.de") && !is_link("hello"));
    }
}
