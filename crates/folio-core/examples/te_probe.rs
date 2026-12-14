//! cargo run -p folio-core --example te_probe -- in.pdf out.pdf <span_index> "new text"
use folio_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut d = PdfDocument::open(std::path::Path::new(&a[1])).unwrap();
    let spans = d.text_spans(0).unwrap();
    if a.len() < 5 {
        for (i, s) in spans.iter().enumerate() {
            println!(
                "{i}: {:?} [{} {} {:.1}pt]",
                s.text, s.font.resource, s.font.base_font, s.size
            );
        }
        return;
    }
    let s = &spans[a[3].parse::<usize>().unwrap()];
    println!("OLD {:?}", s.text);
    let o = d.edit_span(&s.id, &a[4]).unwrap();
    println!("{o:?}");
    d.save(std::path::Path::new(&a[2])).unwrap();
}
