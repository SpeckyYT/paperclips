use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use paperclips::{
    PaperClips, business::Clips, investments::{MAX_STOCKS, Riskiness, Stock}, space::TOTAL_MATTER,
};

const WARMUP: Duration = Duration::from_millis(500);
const SAMPLE: Duration = Duration::from_secs(1);
const SAMPLES: usize = 5;
const TICKS_PER_BATCH: u64 = 16_384;

fn configured_game(space_stage: bool) -> PaperClips {
    let mut game = PaperClips::default();

    game.human_flag = !space_stage;
    game.computational.comp_flag = true;
    game.computational.creativity_flag = true;
    game.computational.processors = 100;
    game.computational.memory = 100;
    game.computational.operations = 10_000.0;
    game.computational.standard_ops = 10_000.0;

    game.qchips.q_flag = true;
    game.investments.engine_flag = true;
    game.investments.riskiness = Riskiness::High;
    game.investments.bankroll = 1_000_000.0;
    game.investments.stocks.extend((0..MAX_STOCKS).map(|_| Stock {
        symbol: Default::default(),
        price: 100.0,
        amount: 1000,
        profit: 0.0,
    }));

    game.wire.buyer_flag = true;
    game.wire.buyer_status = true;
    game.business.funds = 1_000_000.0;
    game.business.clips = Clips::new(1_000_000);
    game.business.unsold_clips = Clips::new(1_000_000);
    game.business.unused_clips = Clips::new(1_000_000);
    game.business.clip_rate = Clips::new(100);

    game.factory.swarm_flag = true;
    game.factory.swarm_slider = 100.0;
    game.factory.factory_level = 100.0;
    game.factory.harvester_level = 100.0;
    game.factory.wire_drone_level = 100.0;
    game.factory.farm_level = 100;

    game.space.space_flag = space_stage;
    game.space.available_matter = TOTAL_MATTER;
    game.space.probe_count = 1_000_000.0;
    game.space.probe_trust = 10.0;
    game.space.probe_speed = 10.0;
    game.space.probe_nav = 10.0;
    game.space.probe_rep = 10.0;
    game.space.probe_haz = 10.0;
    game.space.probe_fac = 10.0;
    game.space.probe_harv = 10.0;
    game.space.probe_wire = 10.0;
    game.space.max_trust = 20.0;
    game.space.drifter_count = 2_000_000.0;

    game.strategy.engine_flag = true;
    game.computational.standard_ops = game.computational.max_operations() as f64;
    game.new_tourney();
    game.run_tourney();

    game
}

fn run_for(game: &mut PaperClips, duration: Duration) -> u64 {
    let end = Instant::now() + duration;
    let mut ticks = 0;
    while Instant::now() < end {
        for _ in 0..TICKS_PER_BATCH {
            black_box(&mut *game).main_tick();
        }
        ticks += TICKS_PER_BATCH;
    }
    ticks
}

fn benchmark(label: &str, space_stage: bool) {
    let mut game = configured_game(space_stage);
    run_for(&mut game, WARMUP);

    let mut rates = Vec::with_capacity(SAMPLES);
    for sample in 1..=SAMPLES {
        let started = Instant::now();
        let ticks = run_for(&mut game, SAMPLE);
        let elapsed = started.elapsed().as_secs_f64();
        let rate = ticks as f64 / elapsed;
        rates.push(rate);
        println!("{label} sample {sample}: {rate:.0} main_tick calls/sec ({:.2} ns/call)", 1e9 / rate);
    }

    rates.sort_by(f64::total_cmp);
    let median = rates[rates.len() / 2];
    println!("{label} median: {median:.0} main_tick calls/sec ({:.2} ns/call)\n", 1e9 / median);
}

fn main() {
    println!("Optimized main_tick throughput; each sample runs for about one second.");
    benchmark("Human/industrial", false);
    benchmark("Autonomous/space", true);
}
