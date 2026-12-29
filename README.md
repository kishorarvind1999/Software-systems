# Software Systems · Embedded Rust, concurrency and modelling

**TU Delft · MSc Software Systems (CESE4015)**

Six assignments explore how software handles events, shares state and uses processor time. The Rust projects include a Cortex-M3 step counter for QEMU, a parallel search tool and a ray-tracer performance study. The modelling assignments describe the controls of an X-ray simulator.

## Embedded step counter

[The host program](3-embedded/runner/src/main.rs) sends commands to firmware for an emulated TI LM3S6965. The user can record a step, update a position, switch views, query the count or reset the display. Coordinates come from the terminal.

```mermaid
flowchart LR
    H["Rust terminal"] -->|"Postcard, checksum, newline"| U["UART0 interrupt"]
    U --> B["1 KiB receive buffer"]
    B --> F["Bare-metal command loop"]
    F -->|"Step count as text"| H
    F --> S["Counter or route view"]
    S --> D["SSI0 display"]
```

I implemented UART configuration and interrupt handling, worked on shared buffer access and command serialization, and developed the counter and route display. Alexandre Meulien added checksum verification. We extended the course’s Cortex-M startup, peripheral access, drawing primitives and QEMU runner.

The [UART handler](3-embedded/embedded-code/src/uart.rs) checks incoming messages before the [main loop](3-embedded/embedded-code/src/main.rs) updates the [display](3-embedded/embedded-code/src/drawing/screen.rs). The CPU waits for interrupts between commands. This prototype uses one receive buffer. Back-to-back commands can overwrite pending input, and a binary byte equal to newline can end a frame early.

From [3-embedded](3-embedded/), use an x86-64 Linux host with Rust, the Thumb target and `qemu-system-arm` for the configured runner. The firmware cross-compiled with nightly Rust and `rust-src`. The project selects stable Rust by default for the run command. QEMU execution remains unverified.

```sh
rustup component add rust-src --toolchain nightly
rustup target add thumbv7m-none-eabi --toolchain nightly
cargo +nightly build --locked -p embedded-assignment-embedded
rustup target add thumbv7m-none-eabi --toolchain stable
cargo run --locked
```

For a manual check, reset with `5`, record a step with `2` and query with `4`. The expected count is `1`.

## Parallel file search

I implemented the [Rayon search](1-concurrency/src/main.rs) around the supplied argument parser and result formatter. Parallel iterators collect paths and search files using a compiled byte regex. An atomic counter assigns an ID to each matching file. Output order can vary.

From [1-concurrency](1-concurrency/), `cargo run --locked -- apple examples/example2` returned four matching files in a local check. The [team report](1-concurrency/Software_Systems_Assignment_1__Concurrency.pdf) records 0.299 s for Rayon, 0.408 s for threads and 5.606 s for async-std on its release workload. Alexandre developed the [threaded](https://github.com/kishorarvind1999/Software-systems/tree/std) and [async](https://github.com/kishorarvind1999/Software-systems/tree/async) versions.

## Ray-tracer performance study

I built a [Criterion benchmark](2-performance/benches/raytracer_benchmark.rs) for the supplied Rusttracer renderer and changed sample normalisation, row locking, triangle calculations and output handling. The [report](2-performance/Software_Systems_Assignment_2__Performance.pdf) and [flame graph](2-performance/flamegraph.svg) document the team’s profiling work.

The report records 8.9443 s initially and 1.0223 s after successive changes on a 30 × 30 scene. Backup writes also changed, and the checked-in reference scene is 500 × 500. Those times apply only to the reported experiment.

**Build limitation** — [mstracer.rs](2-performance/src/raytracer/mstracer.rs) on `main` contains unresolved merge markers. In a separate copy of [revision 2aa8639](https://github.com/kishorarvind1999/Software-systems/tree/2aa86399ab2121cc052d3bcb8cf94391a194f461/2-performance), `cargo test --locked` passed and `cargo bench --locked --bench raytracer_benchmark --no-run` compiled the benchmark. The timings were not rerun.

## X-ray simulator models

I designed all three modelling assignments.

| Assignment | Design |
|---|---|
| [UML notebook](4-uml/uml_assignment.ipynb) | Six PlantUML diagrams describe the components, configuration process, pedal interactions and class relationships. |
| [Statecharts](5-fsm/) | One- and two-plane models use four states to handle overlapping low- and high-intensity video requests. [Design notes and screenshots](5-fsm/Modelling%20Decisions%20and%20Screenshots.docx) |
| [Domain-specific language](6-dsl/DSL_Assignment_Fixed.ipynb) | A grammar, validation rules and a Rust code-generation sketch describe how to configure pedal mappings and projection order. [Four example inputs](6-dsl/examples/) |

These are design artefacts for a simulator. The DSL notebook presents the proposed compiler in Markdown.

[Course assignments](https://cese.ewi.tudelft.nl/software-systems/) · [Original template](https://github.com/kishorarvind1999/Software-systems/tree/template)
