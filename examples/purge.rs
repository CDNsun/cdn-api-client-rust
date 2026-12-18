use cdnsun::CdnApiClient;
use serde_json::json;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let usage = "usage: purge <cdn-id> /path [/another-path ...]";
    let id: u64 = args.next().ok_or(usage)?.parse()?;
    let paths: Vec<_> = args.collect();
    if paths.is_empty() || paths.iter().any(|path| !path.starts_with('/')) {
        return Err(usage.into());
    }
    let client = CdnApiClient::new(&env::var("CDNSUN_USERNAME")?, &env::var("CDNSUN_PASSWORD")?)?;
    let result = client.post(&format!("cdns/{id}/purge"), json!({"purge_paths": paths}))?;
    println!("{result:#}");
    Ok(())
}
