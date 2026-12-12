use cdnsun::Client;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let id: u64 = env::args()
        .nth(1)
        .ok_or("usage: reports <cdn-id>")?
        .parse()?;
    let client = Client::new(&env::var("CDNSUN_USERNAME")?, &env::var("CDNSUN_PASSWORD")?)?;
    let report = client.get(
        &format!("cdns/{id}/reports"),
        &[("type", "GB"), ("period", "24h")],
    )?;
    println!("{report:#}");
    Ok(())
}
