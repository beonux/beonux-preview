// SPDX-License-Identifier: GPL-3.0-or-later
//! The reader as the window uses it: a process of its own, with files made here.
#![cfg_attr(not(target_os = "linux"), allow(missing_docs))]

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io::{Seek, Write};
    use std::os::fd::OwnedFd;
    use std::process::{Child, Command, Stdio};

    use beonux_common::handover::words::Piece;
    use beonux_common::handover::{Event, Handover, Held, Window, hand};
    use beonux_preview_core::ask::{
        COUNT, DRAW, EACH, LETTERS, LOOK, Look, PARTS, SIZES, TEXT, TROUBLE, Trouble, WHERE, read_head, read_sizes,
        write_part,
    };
    use beonux_preview_core::text::{self, Text};
    use beonux_preview_core::view::{Part, Size};

    const PLACES: u8 = 3;
    const PLACE: usize = 400 * 400 * 4;

    pub fn main() {
        let tries: [(&str, fn()); 15] = [
            ("the sizes of all pages come first", sizes),
            ("a part has the colours of the page", colours),
            ("a turned page has its corner elsewhere", turned),
            ("words are drawn with a font of the system", words),
            ("letters come with their places", letters),
            ("letters of a turned page lie on their ink", turned_letters),
            ("many letters come in several pieces", many_letters),
            ("old wishes are not drawn", old_wishes),
            ("many sizes come in several pieces", many_pages),
            ("a file that is no PDF is told", broken),
            ("a PDF without pages is told", empty),
            ("a PDF with too many pages is told", large),
            ("a PDF with a password is told", locked),
            ("a reader that is not started by the window says why", alone),
            ("a cut or changed PDF never hangs the window", damaged),
        ];
        for (name, attempt) in tries {
            attempt();
            println!("ok    {name}");
        }
    }

    /// A PDF whose pages have these sides in points: red at the upper left, blue elsewhere.
    fn pdf(pages: &[(u32, u32)]) -> Vec<u8> {
        drawn(pages, |width, height| {
            let (half, up) = (width / 2, height / 2);
            format!("0 0 1 rg 0 0 {width} {height} re f 1 0 0 rg 0 {up} {half} {up} re f")
        })
    }

    /// A PDF whose pages are drawn by these words of PDF. The font F is not in the file.
    fn drawn(pages: &[(u32, u32)], draw: fn(u32, u32) -> String) -> Vec<u8> {
        let mut objects = vec!["<</Type/Catalog/Pages 2 0 R>>".to_owned(), String::new()];
        let mut kids = String::new();
        let font = "/Resources<</Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>";
        for &(width, height) in pages {
            let drawing = draw(width, height);
            objects.push(format!("<</Length {}>>stream\n{drawing}\nendstream", drawing.len()));
            let content = objects.len();
            objects.push(format!(
                "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {width} {height}]{font}/Contents {content} 0 R>>"
            ));
            kids += &format!("{} 0 R ", objects.len());
        }
        objects[1] = format!("<</Type/Pages/Kids[{kids}]/Count {}>>", pages.len());
        let mut file = b"%PDF-1.4\n".to_vec();
        let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
        for (number, object) in objects.iter().enumerate() {
            table += &format!("{:010} 00000 n \n", file.len());
            writeln!(file, "{} 0 obj{object}endobj", number + 1).unwrap();
        }
        let start = file.len();
        let size = objects.len() + 1;
        write!(
            file,
            "{table}trailer<</Size {size}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF\n"
        )
        .unwrap();
        file
    }

    struct Opened {
        window: Window,
        child: Child,
    }

    impl Drop for Opened {
        fn drop(&mut self) {
            // The window ends the process, whatever it is doing.
            let _ = self.child.kill();
            self.child.wait().unwrap();
        }
    }

    fn open(bytes: &[u8]) -> Opened {
        open_with(bytes, "")
    }

    fn open_with(bytes: &[u8], password: &str) -> Opened {
        let place = std::env::temp_dir().join(format!(
            "beonux-preview-{:?}-{}",
            std::thread::current().id(),
            std::process::id()
        ));
        let mut file = std::fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&place)
            .unwrap();
        // The open file is enough: its name is gone before the reader starts.
        std::fs::remove_file(&place).unwrap();
        file.write_all(bytes).unwrap();
        file.rewind().unwrap();
        let Handover { window, files } = Handover::new(PLACES, PLACE).unwrap();
        let (read, mut write) = std::io::pipe().unwrap();
        write.write_all(password.as_bytes()).unwrap();
        drop(write);
        let mut command = Command::new(env!("CARGO_BIN_EXE_beonux-preview-reader"));
        command
            .args([PLACES.to_string(), PLACE.to_string()])
            .stderr(Stdio::null());
        let all: Vec<OwnedFd> = [file.into(), read.into()].into_iter().chain(files).collect();
        hand(&mut command, all);
        let child = command.spawn().unwrap();
        Opened { window, child }
    }

    impl Opened {
        fn sizes(&mut self) -> Result<Vec<Size>, Trouble> {
            let mut sizes = Vec::new();
            let mut count = 0;
            loop {
                match self.window.hear() {
                    Ok(Event::Note { about: COUNT, value }) => count = value as usize,
                    Ok(Event::Note { about: TROUBLE, value }) => return Err(Trouble::from_number(value)),
                    Ok(Event::Piece(held, 0)) => {
                        let Piece::Bytes(bytes) = held.piece() else {
                            panic!("not bytes")
                        };
                        assert_eq!(bytes.about, SIZES);
                        assert!(read_sizes(&content(&held), count, &mut sizes));
                        if sizes.len() == count {
                            return Ok(sizes);
                        }
                    }
                    Ok(other) => panic!("{other:?}"),
                    Err(_) => return Err(Trouble::Broken),
                }
            }
        }

        fn ask(&self, look: Look, parts: &[Part]) {
            let remote = self.window.remote();
            remote.new_turn(LOOK, look.number()).unwrap();
            for &part in parts {
                let [at, sides] = write_part(part).unwrap();
                remote.note(WHERE, at).unwrap();
                remote.note(DRAW, sides).unwrap();
            }
        }

        /// All letters of a page, however many pieces they come in.
        fn text(&mut self, page: usize) -> Text {
            self.window.remote().note(LETTERS, page as u64).unwrap();
            let mut text = Text::default();
            loop {
                let Event::Piece(held, 0) = self.window.hear().unwrap() else {
                    panic!("no letters")
                };
                assert!(matches!(held.piece(), Piece::Bytes(bytes) if bytes.about == TEXT));
                let bytes = content(&held);
                let (of, more, letters) = read_head(&bytes).unwrap();
                assert!(of == page && text.read(letters));
                if !more {
                    return text;
                }
            }
        }

        fn picture(&mut self) -> (u64, Held) {
            match self.window.hear().unwrap() {
                Event::Piece(held, page) => (page, held),
                other => panic!("{other:?}"),
            }
        }
    }

    fn content(held: &Held) -> Vec<u8> {
        let mut bytes = vec![0; held.bytes()];
        held.copy(&mut bytes);
        bytes
    }

    /// Red, green and blue at a point.
    fn colour(held: &Held, across: usize, down: usize) -> [u8; 3] {
        let Piece::Picture(picture) = held.piece() else {
            panic!("not a picture")
        };
        let at = down * picture.row as usize + 4 * across;
        let bytes = content(held);
        assert_eq!(bytes[at + 3], 255, "paper covers everything");
        [bytes[at + 2], bytes[at + 1], bytes[at]]
    }

    const RED: [u8; 3] = [255, 0, 0];
    const BLUE: [u8; 3] = [0, 0, 255];
    const PLAIN: Look = Look { dots: 72, quarters: 0 };

    const fn part(page: usize, left: u32, top: u32, width: u32, height: u32) -> Part {
        Part {
            page,
            left,
            top,
            width,
            height,
        }
    }

    fn sizes() {
        let mut opened = open(&pdf(&[(200, 300), (595, 842)]));
        assert_eq!(
            opened.sizes().unwrap(),
            [Size::new(20_000, 30_000), Size::new(59_500, 84_200)]
        );
    }

    fn colours() {
        let mut opened = open(&pdf(&[(100, 100), (200, 300)]));
        opened.sizes().unwrap();
        // A note that only a newer reader knows changes nothing.
        opened.window.remote().note(200, 7).unwrap();
        // The second page is red up to 100 from the left and 150 from the top.
        opened.ask(PLAIN, &[part(1, 80, 130, 40, 40)]);
        let (page, held) = opened.picture();
        assert_eq!(page, 1);
        assert_eq!([colour(&held, 0, 0), colour(&held, 19, 19)], [RED, RED]);
        assert_eq!([colour(&held, 21, 0), colour(&held, 0, 21)], [BLUE, BLUE]);
        drop(held);
        // At twice the size the edge is twice as far.
        let look = Look { dots: 144, ..PLAIN };
        opened.ask(look, &[part(1, 190, 290, 20, 20)]);
        let (_, held) = opened.picture();
        assert_eq!(
            [colour(&held, 9, 9), colour(&held, 11, 9), colour(&held, 9, 11)],
            [RED, BLUE, BLUE]
        );
    }

    fn turned() {
        let mut opened = open(&pdf(&[(200, 300)]));
        opened.sizes().unwrap();
        // The red corner goes round to the right.
        for (quarters, width, height, corner) in [
            (0, 200, 300, (0, 0)),
            (1, 300, 200, (1, 0)),
            (2, 200, 300, (1, 1)),
            (3, 300, 200, (0, 1)),
        ] {
            opened.ask(Look { dots: 72, quarters }, &[part(0, 0, 0, width, height)]);
            let (_, held) = opened.picture();
            for (across, down) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                let point = |side: u32, far: u32| (side / 4 + far * side / 2) as usize;
                let seen = colour(&held, point(width, across), point(height, down));
                let right = if (across, down) == corner { RED } else { BLUE };
                assert_eq!(seen, right, "{quarters} quarters, {across} {down}");
            }
        }
    }

    /// The font is not in the file, so the reader must find one although it is locked in.
    fn words() {
        let file = drawn(&[(400, 100)], |_, _| {
            "BT /F 48 Tf 20 30 Td (Beonux Preview) Tj ET".to_owned()
        });
        let mut opened = open(&file);
        opened.sizes().unwrap();
        opened.ask(PLAIN, &[part(0, 0, 0, 400, 100)]);
        let (_, held) = opened.picture();
        let bytes = content(&held);
        let dark = bytes.as_chunks::<4>().0.iter().filter(|point| point[0] < 64).count();
        assert!((1_000..8_000).contains(&dark), "{dark} dark points");
        if let Some(place) = std::env::var_os("BEONUX_PREVIEW_PICTURE") {
            let grey: Vec<u8> = bytes.as_chunks::<4>().0.iter().map(|point| point[0]).collect();
            std::fs::write(place, [b"P5 400 100 255\n", &grey[..]].concat()).unwrap();
        }
    }

    fn old_wishes() {
        let mut opened = open(&pdf(&[(400, 400); 50]));
        opened.sizes().unwrap();
        // Someone scrolls for a third of a second, faster than the pages can be drawn.
        for _ in 0..20 {
            let all: Vec<Part> = (0..PARTS).map(|page| part(page, 0, 0, 400, 400)).collect();
            opened.ask(PLAIN, &all);
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
        opened.ask(PLAIN, &[part(7, 0, 0, 10, 10)]);
        // What was asked before is neither shown nor waited for.
        let (page, held) = opened.picture();
        assert_eq!((page, held.bytes()), (7, 10 * 10 * 4));
    }

    fn many_pages() {
        let count = PLACE / EACH + 1;
        let pages: Vec<(u32, u32)> = (0..count as u32).map(|number| (100 + number % 50, 100)).collect();
        let sizes = open(&pdf(&pages)).sizes().unwrap();
        assert_eq!(sizes.len(), count);
        assert_eq!(sizes[count - 1].width(), 100 * pages[count - 1].0);
    }

    fn broken() {
        assert_eq!(open(b"not a PDF at all").sizes(), Err(Trouble::Broken));
        assert_eq!(open(b"").sizes(), Err(Trouble::Broken));
    }

    fn empty() {
        assert_eq!(open(&pdf(&[])).sizes(), Err(Trouble::Empty));
    }

    /// The file says that it has this many pages. Its table has room for them, or poppler counts none.
    fn large() {
        let one = String::from_utf8(pdf(&[(9, 9)])).unwrap();
        let (start, end) = one.split_once("trailer<</Size 5").expect("a file of four objects");
        let free = "0000000000 65535 f \n".repeat(100_000);
        let many = format!("{start}{free}trailer<</Size 100005{end}")
            .replace("xref\n0 5\n", "xref\n0 100005\n")
            .replace("/Count 1>>", "/Count 100001>>");
        assert_eq!(open(many.as_bytes()).sizes(), Err(Trouble::Large));
    }

    /// Made with Ghostscript: 128 bits, one line of text, and the password "sésame", once as
    /// UTF-8 and once as Latin-1.
    const LOCKED: [&[u8]; 2] = [
        include_bytes!("files/locked.pdf"),
        include_bytes!("files/locked-latin1.pdf"),
    ];

    fn locked() {
        for file in LOCKED {
            assert_eq!(open(file).sizes(), Err(Trouble::Locked));
            for wrong in ["sesame", "sésamé", &"x".repeat(5_000)] {
                assert_eq!(open_with(file, wrong).sizes(), Err(Trouble::Locked), "{wrong}");
            }
            let mut opened = open_with(file, "sésame");
            assert_eq!(opened.sizes().unwrap(), [Size::new(20_000, 10_000)]);
            opened.ask(PLAIN, &[]);
            assert_eq!(opened.text(0).copy(0..99), "Locked page");
        }
    }

    /// Search and copying build on the place of each letter.
    fn letters() {
        let file = drawn(&[(400, 100); 2], |_, _| {
            "BT /F 20 Tf 20 70 Td (Beonux) Tj 0 -40 Td (Preview) Tj ET".to_owned()
        });
        let mut opened = open(&file);
        opened.sizes().unwrap();
        opened.ask(PLAIN, &[]);
        let text = opened.text(1);
        assert_eq!(text.copy(0..99), "Beonux\nPreview");
        // The first line stands 70 from the lower end, 30 from the top.
        let marks = text.marks(text.find("beonux preview").remove(0));
        let [first, second] = marks[..] else {
            panic!("{marks:?}")
        };
        for (mark, line) in [(first, 3_000), (second, 7_000)] {
            assert_eq!(mark.left, 2_000);
            assert!((mark.top..=mark.bottom).contains(&(line - 500)), "{mark:?}");
            assert!((1_000..3_000).contains(&(mark.bottom - mark.top)), "{mark:?}");
            assert!((7_000..11_000).contains(&mark.right), "{mark:?}");
        }
        // A page that is only drawn has none.
        let mut drawing = open(&pdf(&[(100, 100)]));
        drawing.sizes().unwrap();
        drawing.ask(PLAIN, &[]);
        assert_eq!(drawing.text(0).count(), 0);
    }

    /// The marks lie over the ink also when the file itself turns the page.
    fn turned_letters() {
        let file = drawn(&[(400, 100)], |_, _| "BT /F 40 Tf 20 30 Td (IIIIII) Tj ET".to_owned());
        let file = String::from_utf8(file)
            .unwrap()
            .replace("/MediaBox", "/Rotate 90/MediaBox");
        let mut opened = open(file.as_bytes());
        let size = opened.sizes().unwrap()[0];
        assert_eq!(size, Size::new(10_000, 40_000));
        opened.ask(PLAIN, &[]);
        let marks: Vec<_> = opened.text(0).marks(0..6);
        opened.ask(PLAIN, &[part(0, 0, 0, 100, 400)]);
        let (_, held) = opened.picture();
        let bytes = content(&held);
        let (mut ink, mut under) = (0, 0);
        for (number, _) in bytes
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, point)| point[0] < 64)
        {
            let (across, down) = ((number % 100) as u32 * 100, (number / 100) as u32 * 100);
            ink += 1;
            under +=
                usize::from(marks.iter().any(|mark| {
                    (mark.left..=mark.right).contains(&across) && (mark.top..=mark.bottom).contains(&down)
                }));
        }
        assert!(ink > 100 && under == ink, "{under} of {ink}: {marks:?}");
    }

    /// A page with more letters than one place holds, and one that is not there.
    fn many_letters() {
        let file = drawn(&[(5_000, 5_000)], |_, _| {
            let line = "0 -9 Td (The quick brown fox jumps over the lazy dog and runs away again) Tj ";
            format!("BT /F 8 Tf 20 4900 Td {} ET", line.repeat(540))
        });
        let mut opened = open(&file);
        opened.sizes().unwrap();
        opened.ask(PLAIN, &[]);
        let text = opened.text(0);
        assert!(
            text.count() > PLACE / text::EACH,
            "{} letters are too few",
            text.count()
        );
        assert_eq!(text.find("runs away").len(), 540);
        // A page that is not there has no letters, and pages may be asked for in any order.
        assert_eq!(opened.text(7).count(), 0);
        assert!(opened.text(0).count() > 0);
        // Someone scrolls away: the rest of the old answer does not come.
        opened.window.remote().note(LETTERS, 0).unwrap();
        opened.ask(PLAIN, &[]);
        assert_eq!(opened.text(7).count(), 0);
    }

    fn alone() {
        let said = |numbers: &[&str]| {
            let mut command = Command::new(env!("CARGO_BIN_EXE_beonux-preview-reader"));
            hand(command.args(numbers), vec![std::io::pipe().unwrap().0.into()]);
            let ended = command.output().unwrap();
            assert!(!ended.status.success());
            String::from_utf8(ended.stderr).unwrap()
        };
        assert_eq!(said(&[]), "beonux-preview-reader: COUNT and SIZE are needed\n");
        assert_eq!(
            said(&["3", "4096"]),
            "beonux-preview-reader: five open files are needed\n"
        );
    }

    /// Cut a good PDF at many places, and change a byte at many. Whatever poppler makes of it,
    /// each page that is promised can be asked for, and an answer or an end comes.
    fn damaged() {
        let good = pdf(&[(200, 300), (300, 200)]);
        let mut files: Vec<Vec<u8>> = (0..good.len()).step_by(29).map(|at| good[..at].to_vec()).collect();
        files.extend((0..good.len()).step_by(7).map(|at| {
            let mut changed = good.clone();
            changed[at] ^= 0x15;
            changed
        }));
        let (tell, told) = std::sync::mpsc::channel();
        for some in files.chunks(files.len().div_ceil(4)) {
            let (some, tell) = (some.to_vec(), tell.clone());
            std::thread::spawn(move || some.iter().for_each(|file| tell.send(shows(file)).unwrap()));
        }
        let mut shown = 0;
        for _ in 0..files.len() {
            let shows = told.recv_timeout(std::time::Duration::from_secs(20));
            shown += usize::from(shows.expect("a file got no answer"));
        }
        assert!(shown > 10, "poppler repairs some of them");
    }

    fn shows(file: &[u8]) -> bool {
        let mut opened = open(file);
        let Ok(sizes) = opened.sizes() else {
            return false;
        };
        opened.ask(PLAIN, &[part(sizes.len() - 1, 0, 0, 50, 50)]);
        opened.window.hear().is_ok()
    }
}
