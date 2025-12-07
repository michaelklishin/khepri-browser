# (Example) [Khepri](https://github.com/rabbitmq/khepri) Browser in Rust: both CLI and Web UI

This tiny project is an example of how [`edp-rs`](https://github.com/michaelklishin/edp-rs) can be used
to interact with Erlang/Elixir/BEAM-based systems from Rust.

## Running

Since this is an example, all the commands below are `cargo run`-based.

### Display the Khepri Tree

```shell
cargo run --bin khepri-cli '--' tree export -n rabbit@hostname
```

### List Projections

```
cargo run --bin khepri-cli '--' projections list -n rabbit@hostname
```

### Dump a Projection

```
cargo run --bin khepri-cli '--' projections dump --name rabbit_khepri_exchange -n rabbit@hostname
```


### Start a Web Browser

```shell
cargo run --bin khepri-web '--' --node rabbit@hostname
```

then navigate to [`http://127.0.0.1:15693`](http://127.0.0.1:15693).


## License

This software is dual-licensed under the MIT License and the Apache License, Version 2.0.


## Copyright

(c) 2025-2026 Michael S. Klishin and Contributors.
