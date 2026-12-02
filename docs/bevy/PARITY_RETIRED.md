# Parity rows retired by the user's changes

After the port the answer key (`build/oracle`, pinned in `docs/bevy/oracle-index.json`, with `docs/bevy/cvc-tag*.txt`) stays the
port's parity reference, with the user's rulings off (M6-R3). A change the user asks for after the port is gated by Rust-vs-Rust
baselines (`docs/bevy/ref/README.md`). When such a change moves a parity row, the row is retired here with one line: the row, the date,
the change and its DEVLOG §. No tool reads this file: each gate command names the rows it skips.

| Row | Date | Change | DEVLOG § |
|---|---|---|---|
