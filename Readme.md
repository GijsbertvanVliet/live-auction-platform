## Live Auction platform

This is a practice project used to familiarize myself with some rust frameworks.
The idea is to create an auction platform where the auctioneer can create Lots and bidders can bid on these lots.
An api with a postgres backend is used to store and get information about lots and bids. Furthermore bids are published to kafka and a Processor consumes this kafka topic in order to store bids on a lot in postgres.

![Basic architecture](docs/BasicArchitecture.png)
