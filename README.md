# axum-to-production

## requirement

- **sqlx-cli**
    ```bash
    cargo install sqx-cli
    
    # generate migrations
    sqlx migrate add initial_setup
    
    ```
- docker
    ```shell
    docker pull posgres:latest
    ```

## run 
```shell
# in project directory
bash /scripts/init_db.sh

# test
cargo nextest run 

# deploy
cargo build --release --bin axum-to-production
./target/release/axum-to-production
```