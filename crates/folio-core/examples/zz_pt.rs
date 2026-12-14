fn main() {
    let a: Vec<String> = std::env::args().collect();
    let d = folio_core::PdfDocument::open(std::path::Path::new(&a[1])).unwrap();
    for p in 0..d.page_count() { print!("{}\u{1e}", d.page_text(p).unwrap()); }
}
