use clap::Parser;
use serde::Deserialize;

#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Args {
    #[arg(short, long)]
    pub username: String,
}

#[derive(Deserialize, Debug)]
pub struct User {
    pub login: String,
    pub name: Option<String>,
    pub public_repos: u32,
    pub followers: u32,
}

pub async fn search_github_user(username: &str) -> Result<User, reqwest::Error> {
    let url: String = format!("https://api.github.com/users/{}", username);

    let response = reqwest::Client::new()
        .get(&url)
        .header("User-Agent", "github-searcher")
        .send()
        .await?;

    let user = response.error_for_status()?.json::<User>().await?;

    Ok(user)
}
