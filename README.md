# Example Rust CLI To Search GitHub Users
Simple Rust CLI Project Just to Learn How To Use `crates` and GET requests.


## How to Run
Command:
```bash
cargo run -- --username <USERNAME>
```

\
Tip:
```bash
cargo run -- --username ejrgeek
```

\
Expected Output:
```
@@@@@@@ GITHUB SEACHER @@@@@@@
Username: ejrgeek
Name: Erlon Júnior
Public repos: 74
Followers: 116
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
```


## Dependencies:
`cargo add`:
- `serde`
- `serde --features derive`
- `reqwest --features json`
- `tokio --features full`
- `clap --features derive`



## Future proposal:
Create a user scraper CLI across various social media platforms.