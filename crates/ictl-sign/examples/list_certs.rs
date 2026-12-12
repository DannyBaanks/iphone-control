//! 诊断：列出团队里的签名证书（不打印私钥）。
//! cargo run -p ictl-sign --example list_certs [-- <数据目录>/account]
use ictl_sign::AccountDir;

#[tokio::main]
async fn main() {
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = std::env::args().nth(1).map(std::path::PathBuf::from).unwrap_or_else(|| {
        std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".local/share/iphone-control/account")
    });
    let session = AccountDir { dir, anisette_url: None }.session().await.expect("session");
    println!("team {}", session.team_id);
    for line in session.describe_certificates().await.expect("list") {
        println!("{line}");
    }
}
