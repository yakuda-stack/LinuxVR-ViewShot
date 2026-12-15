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

pub fn link_url(text: &str) -> Option<String> {
    let t = text.trim();
    if t.is_empty() || t.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let low = t.to_lowercase();
    if low.starts_with("http://") || low.starts_with("https://") {
        Some(t.to_string())
    } else if low.starts_with("www.") {
        Some(format!("https://{t}"))
    } else {
        None
    }
}

pub fn open_link(url: &str) -> std::io::Result<()> {
    let Some(url) = link_url(url) else {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "no http(s) link"));
    };
    crate::actions::spawn_detached(&["xdg-open", &url])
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

    #[test]
    fn open_link_only_takes_http() {
        assert_eq!(link_url(" https://a.de/x "), Some("https://a.de/x".to_string()));
        assert_eq!(link_url("www.a.de"), Some("https://www.a.de".to_string()));
        for bad in ["hello", "file:///etc/passwd", "javascript:alert(1)", "ftp://a.de", "", "https://a.de/x y", "-https://a.de"] {
            assert!(link_url(bad).is_none(), "{bad}");
            assert_eq!(open_link(bad).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
        }
    }
}
