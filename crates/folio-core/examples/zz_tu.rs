fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = lopdf::Document::load(&a[1]).unwrap();
    let page = *d.get_pages().values().nth(a[2].parse().unwrap()).unwrap();
    let fonts = d.get_page_fonts(page).unwrap();
    let f = fonts.get(a[3].as_bytes()).unwrap();
    println!("{:?}", f.get(b"BaseFont"));
    let tu = f.get(b"ToUnicode").unwrap().as_reference().unwrap();
    let s = d.get_object(tu).unwrap().as_stream().unwrap();
    println!(
        "{}",
        String::from_utf8_lossy(&s.decompressed_content().unwrap_or(s.content.clone()))
    );
}
