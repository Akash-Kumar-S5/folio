use folio_core::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut d = PdfDocument::open(std::path::Path::new(&a[1])).unwrap();
    let p: usize = a[2].parse().unwrap();
    let other: usize = a[3].parse().unwrap();
    let before: Vec<_> = d
        .text_spans(other)
        .unwrap()
        .into_iter()
        .map(|s| (s.text, s.font.resource, s.id))
        .collect();
    let spans = d.text_spans(p).unwrap();
    let s = spans
        .iter()
        .find(|s| s.text.contains(&a[4]))
        .unwrap()
        .clone();
    println!("edit {:?} {:?}", s.text, d.edit_span(&s.id, &a[5]));
    let out = "/private/tmp/claude-501/s/195013745232/scratchpad/o2.pdf";
    d.save(std::path::Path::new(out)).unwrap();
    let r = PdfDocument::open(std::path::Path::new(out)).unwrap();
    let after: Vec<_> = r
        .text_spans(other)
        .unwrap()
        .into_iter()
        .map(|s| (s.text, s.font.resource, s.id))
        .collect();
    for b in &before {
        if !after.iter().any(|x| x.0 == b.0) {
            println!("BEFORE only {:?}", b);
        }
    }
    for x in &after {
        if !before.iter().any(|b| b.0 == x.0) {
            println!("AFTER only {:?}", x);
        }
    }
}
