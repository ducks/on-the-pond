// Local renderer for the generated README. GitHub supplies its own styling.
use pulldown_cmark::{Options, Parser, html};
use std::fs;
fn main() -> std::io::Result<()> {
    let md = fs::read_to_string("examples/pond/README.md")?;
    let mut page = String::from(
        r#"<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>On the Pond · Field study</title>
<style>
:root{color-scheme:dark;--bg:#0b121d;--text:#e8edf6;--accent:#ffd483;--soft:#a5b9c9;--border:#293747;--paper:#142030}
@media(prefers-color-scheme:light){:root{color-scheme:light;--bg:#faf8f2;--text:#192a32;--accent:#8f4218;--soft:#4b6271;--border:#cad5d4;--paper:#f1eee6}}
body{max-width:960px;margin:3vw auto;padding:0 16px 60px;background:var(--bg);color:var(--text);font:16px/1.55 system-ui,sans-serif}
img{width:100%;display:block;image-rendering:pixelated}
h3{font-size:1.55em;letter-spacing:-.025em;margin-bottom:0}
p,li{max-width:78ch}p:first-child{max-width:none}
a,strong{color:var(--accent)} em,summary{color:var(--soft)}
code{font: .9em ui-monospace,monospace}pre{padding:14px;background:var(--paper);overflow:auto}
details{border-top:1px solid var(--border);overflow:auto}
summary{padding:14px 0;cursor:pointer}summary:hover{text-decoration:underline}
table{border-collapse:collapse;width:100%;font-size:clamp(12px,2.7vw,15px);margin-bottom:1em}
th,td{text-align:left;border-bottom:1px solid var(--border);padding:6px 4px}
</style><body>"#,
    );
    html::push_html(
        &mut page,
        Parser::new_ext(&md, Options::ENABLE_TABLES | Options::ENABLE_GFM),
    );
    page.push_str("</body></html>");
    fs::write(
        "target/pond.html",
        page.replace("src=\"pond.gif\"", "src=\"../examples/pond/pond.gif\"")
            .replace(
                "href=\"history.jsonl\"",
                "href=\"../examples/pond/history.jsonl\"",
            ),
    )
}
