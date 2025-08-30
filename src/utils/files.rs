use std::path::Path;

pub fn has_extension(filename: &str, ext: &str) -> bool {
    filename
        .to_lowercase()
        .ends_with(&format!(".{}", ext.to_lowercase()))
}

pub fn get_file_icon(filename: &str) -> &'static str {
    if has_extension(filename, "txt") || has_extension(filename, "md") {
        "📄"
    } else if has_extension(filename, "png")
        || has_extension(filename, "jpg")
        || has_extension(filename, "jpeg")
    {
        "🖼️"
    } else if has_extension(filename, "pdf") {
        "📕"
    } else if has_extension(filename, "doc") || has_extension(filename, "docx") {
        "📘"
    } else if has_extension(filename, "xls") || has_extension(filename, "xlsx") {
        "📊"
    } else if has_extension(filename, "ppt") || has_extension(filename, "pptx") {
        "📙"
    } else {
        "📎"
    }
}

pub fn read_file_content(path: &Path) -> String {
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    if has_extension(filename, "png")
        || has_extension(filename, "jpg")
        || has_extension(filename, "jpeg")
    {
        if let Ok(img_bytes) = std::fs::read(path) {
            format!("[Image: {} - {} bytes]", filename, img_bytes.len())
        } else {
            "[Image file - could not read]".to_string()
        }
    } else if has_extension(filename, "pdf") {
        "[PDF file - content not readable as text]".to_string()
    } else if has_extension(filename, "doc") || has_extension(filename, "docx") {
        "[Word document - content not readable as text]".to_string()
    } else if has_extension(filename, "xls") || has_extension(filename, "xlsx") {
        "[Excel spreadsheet - content not readable as text]".to_string()
    } else if has_extension(filename, "ppt") || has_extension(filename, "pptx") {
        "[PowerPoint presentation - content not readable as text]".to_string()
    } else if let Ok(text_content) = std::fs::read_to_string(path) {
        text_content
    } else {
        "[Binary file - content not readable as text]".to_string()
    }
}
