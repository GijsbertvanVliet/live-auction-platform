## Live Auction platform

This is a practice project used to familiarize myself with some rust frameworks.
The idea is to create an auction platform where the auctioneer can create Lots and bidders can bid on these lots.
An api with a postgres backend is used to store and get information about lots and bids. Furthermore bids are published to kafka and a Processor consumes this kafka topic in order to store bids on a lot in postgres.

![Basic architecture](docs/BasicArchitecture.png)

### Used frameworks

- [Axum](https://docs.rs/axum/latest/axum/) for api endpoint definitions.
- [Serde json](https://docs.rs/serde_json/latest/serde_json/) for json (de)serialization.
- [Rdkafka](https://docs.rs/rdkafka/latest/rdkafka/) for the kafka connection
- [Apache avro](https://docs.rs/apache-avro/latest/apache_avro/) for avro (de)serialization.
- [Tokio](https://tokio.rs/) for multi threaded processing.
- [Jsonwebtoken](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/) for keycloak web token authentication.
- [Tracing](https://docs.rs/tracing/latest/tracing/) for structured logging.
- [Thiserror](https://docs.rs/thiserror/latest/thiserror/) for custom error creation.
- [Anyhow](https://docs.rs/anyhow/latest/anyhow/) used for idiomatic error handling.
- [Uuid](https://docs.rs/uuid/latest/uuid/) for uuid creation.
- [Dotenvy](https://docs.rs/dotenvy/latest/dotenvy/) for handling environment variables from `.env` files.
- [Testcontainers](https://docs.rs/testcontainers/latest/testcontainers/) for spinning up docker containers in integration tests.
- [Time](https://crates.io/crates/time) for dealing with times.
- [Sqlx](https://docs.rs/sqlx/latest/sqlx/) for postgres connections.
- [Config](https://docs.rs/config/latest/config/) for application configuration.
