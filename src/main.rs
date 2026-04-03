use clap::Parser;

use github_search_engine::Args;
use github_search_engine::search_github_user;

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let username = args.username;

    println!("{:@^30}", " GITHUB USER SEARCH ");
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
