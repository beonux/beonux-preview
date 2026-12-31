// SPDX-License-Identifier: GPL-3.0-or-later
//! PDF files that are made for a test.

/// A PDF whose pages have a red upper half and a blue lower one.
pub fn pdf(count: usize) -> Vec<u8> {
    drawn(&vec![
        "0 0 1 rg 0 0 600 800 re f 1 0 0 rg 0 400 600 400 re f".to_owned();
        count
    ])
}

/// A PDF with these drawings on pages of 600 by 800, and a font F.
pub fn drawn(drawings: &[String]) -> Vec<u8> {
    let mut objects = vec!["<</Type/Catalog/Pages 2 0 R>>".to_owned(), String::new()];
    let mut kids = String::new();
    let count = drawings.len();
    for drawing in drawings {
        objects.push(format!("<</Length {}>>stream\n{drawing}\nendstream", drawing.len()));
        let font = "/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>";
        let page = format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]{font}/Contents");
        objects.push(format!("{page} {} 0 R>>", objects.len()));
        kids += &format!("{} 0 R ", objects.len());
    }
    objects[1] = format!("<</Type/Pages/Kids[{kids}]/Count {count}>>");
    file_of(&objects, "")
}

/// A PDF with these objects, the first of which is its catalogue.
pub fn file_of(objects: &[String], more: &str) -> Vec<u8> {
    let mut file = "%PDF-1.4\n".to_owned();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (number, object) in objects.iter().enumerate() {
        table += &format!("{:010} 00000 n \n", file.len());
        file += &format!("{} 0 obj{object}endobj\n", number + 1);
    }
    let start = file.len();
    let end = format!(
        "trailer<</Size {}/Root 1 0 R{more}>>\nstartxref\n{start}\n%%EOF\n",
        objects.len() + 1
    );
    (file + &table + &end).into_bytes()
}
