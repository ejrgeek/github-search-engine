use clap::Parser;
use serde::Deserialize;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long)]
    username: String,
}

#[derive(Deserialize, Debug)]
struct User {
    login: String,
    name: Option<String>,
    public_repos: u32,
    followers: u32,
}

async fn search_github_user(username: &str) -> Result<User, reqwest::Error> {
    let url: String = format!("https://api.github.com/users/{}", username);

    let response = reqwest::Client::new()
        .get(&url)
        .header("User-Agent", "github-searcher")
        .send()
        .await?;

    let user = response.error_for_status()?.json::<User>().await?;

    Ok(user)
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let username = args.username;

    println!("{:@^30}", " GITHUB SEACHER USER ");
    match search_github_user(&username).await {
        Ok(user) => {
            println!("Username: {}", user.login);
            match user.name {
                Some(name) => println!("Name: {name}",),
                None => println!("Name: Not informed!"),
            }
            println!("Public repos: {}", user.public_repos);
            println!("Followers: {}", user.followers);
        }
        Err(error) => println!("Error searching for user: {:?}", error),
    }
    println!("{:@^30}", "");
}
