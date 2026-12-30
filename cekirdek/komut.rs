//! `SocialWorkbench.exe mcp`: yapay zekâ köprüsünü başlatır. Başka komut yoktur.

pub fn calistir() -> Option<i32> {
    (std::env::args().nth(1)?.as_str() == "mcp").then(crate::mcp::calistir)
}
