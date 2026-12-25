use common::*;
pub use wasm_bindgen::prelude::*;

// this needs to come before behaviour and predicate implementations
pub fn enum_dispatch_trait() {
    use dpt::*;
    behaviour_trait!();
    predicate_trait!();
}

pub mod common;
pub mod swamp;

#[cfg(feature = "arena-spawn-and-swamp")]
use swamp as mode;

#[cfg(feature = "arena-spawn-and-swamp")]
#[wasm_bindgen(js_name = loop)]
pub fn tick() {
    // create plan config
    #[derive(Serialize, Deserialize)]
    pub struct Config;
    impl dpt::Config for Config {
        type Predicate = mode::predicate::Predicates;
        type Behaviour = mode::behaviour::Behaviours<Self>;
    }
    // store static plan
    static mut PLAN: Option<dpt::Plan<Config>> = None;
    // init and run plan
    unsafe {
        PLAN.get_or_insert_with(|| {
            logging::init(logging::Info);
            info!("{:?}", game::arena_info());

            dpt::Plan::new(
                mode::behaviour::RootBehaviour::default().into(),
                "root",
                1,
                true,
            )
        })
        .run();
    }
}
