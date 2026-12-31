# rift

<p align="center">
    <em>An asynchronous Riot Games API client for Rust.</em>
</p>

<p align="center">
    <a href="https://www.rust-lang.org"><img alt="rust" src="https://img.shields.io/badge/rust-2024-orange.svg?style=flat-square"></a>
    <a href="LICENSE"><img alt="license" src="https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square"></a>
</p>

<br>

rift has a method for each endpoint of the Riot Games API. The endpoints and models are generated from an OpenAPI specification. The client respects the rate limits of the API and retries failed requests. The workspace also includes `dragon`, a client for the static data of Data Dragon and CommunityDragon.
