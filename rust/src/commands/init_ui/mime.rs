use super::*;
pub fn mime(name: &str) -> Option<u8> {
    if name.ends_with(".png") {
        return Some(AssetListFile::MIME_IMAGE_PNG);
    }
    if name.ends_with(".jpg") {
        return Some(AssetListFile::MIME_IMAGE_JPG);
    }
    if name.ends_with(".mp4") {
        return Some(AssetListFile::MIME_VIDEO_MP4);
    }
    None
}
