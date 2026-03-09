use scraper::{Html, Selector};

fn main() {
    let html = r#"
    <!doctype html><html lang="en"><head><title>Example Domain</title><meta name="viewport" content="width=device-width, initial-scale=1"><style>body{background:#eee;width:60vw;margin:15vh auto;font-family:system-ui,sans-serif}h1{font-size:1.5em}div{opacity:0.8}a:link,a:visited{color:#348}</style></head><body><div><h1>Example Domain</h1><p>This domain is for use in documentation examples without needing permission. Avoid use in operations.</p><p><a href="https://iana.org/domains/example">Learn more</a></p></div></body></html>"#;

    let document = Html::parse_document(html);
    let fragment = Html::parse_fragment(html);

    let selector = Selector::parse("body").unwrap();

    for element in fragment.select(&selector) {
        println!("Found element in fragment: {}", element.value().name());
    }

    for element in document.select(&selector) {
        println!("Found element in document: {}", element.value().name());
    }
}
