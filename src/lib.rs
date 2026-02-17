use std::io::Write;
use wit_bindgen;
use crate::exports::sizumita::ferris::says::Guest;

wit_bindgen::generate!({
    generate_all,
});

struct Ferris;

impl Guest for Ferris {
    fn say(text: String) -> () {
        let mut writer = std::io::stdout();
        ferris_says::say(&text, 100, &mut writer).unwrap();
        writer.flush().unwrap();
    }
}

export!(Ferris);
