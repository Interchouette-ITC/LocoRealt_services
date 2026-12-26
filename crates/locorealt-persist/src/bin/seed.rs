//! Migrate then seed catalog (and optional admin from `ADMIN_EMAIL` / `ADMIN_PASSWORD`) using `DATABASE_URL`.

use locorealt_persist::seed_from_env;

#[tokio::main]
async fn main() -> Result<(), locorealt_persist::PersistError> {
    seed_from_env().await?;
    println!("seed applied");
    Ok(())
}
