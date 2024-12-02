use criterion::{criterion_group, criterion_main, Criterion};
use rusttracer::config::Config;

pub fn raytracer_benchmark(c: &mut Criterion) {
    c.bench_function("benchmarking raytracer", |b|{

        b.iter(|| {
            Config::load("configurations/reference.yml")
                .unwrap()
                .run()
                .unwrap();
        })
    }); //benchmark
}


// Define Criterion benchmark group and entry point
criterion_group!(benches, raytracer_benchmark);
criterion_main!(benches);