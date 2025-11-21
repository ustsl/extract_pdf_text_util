fn main() {
    let pdf_bytes = std::fs::read("1.pdf").expect("no pdf");
    let text = pdf_text::extract_text(&pdf_bytes);
    println!("{}", text);
}
