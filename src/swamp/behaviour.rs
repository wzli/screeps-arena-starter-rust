use crate::common::*;
use dpt::behaviour::*;

#[enum_dispatch(Behaviour<C>)]
#[derive(Serialize, Deserialize, FromAny)]
pub enum Behaviours<C: Config> {
    AllSuccessStatus,
    AnySuccessStatus,
    EvaluateStatus(EvaluateStatus<C>),
    ModifyStatus(ModifyStatus<C>),

    MultiBehaviour(MultiBehaviour<C>),
    RepeatBehaviour(RepeatBehaviour<C>),
    SequenceBehaviour,
    FallbackBehaviour,
    MaxUtilBehaviour,

    RootBehaviour,
    HarvestBehaviour,
    AttackBehaviour,
}

#[derive(Serialize, Deserialize, Default)]
pub struct RootBehaviour {
    #[serde(skip)]
    my_spawns: Vec<StructureSpawn>,
    #[serde(skip)]
    op_spawns: Vec<StructureSpawn>,
    #[serde(skip)]
    my_creeps: Vec<Creep>,
    #[serde(skip)]
    op_creeps: Vec<Creep>,

    attack_parts: Vec<Part>,
}

impl<C: Config> Behaviour<C> for RootBehaviour {
    fn status(&self, _plan: &Plan<C>) -> Option<bool> {
        None
    }

    fn on_entry(&mut self, plan: &mut Plan<C>) {
        // set params
        self.attack_parts = gen_parts(&[(Part::Move, 5), (Part::Attack, 5)]);

        // get spawns
        let spawns = get_objects_by_prototype(prototypes::STRUCTURE_SPAWN);
        (self.my_spawns, self.op_spawns) =
            spawns.into_iter().partition(|x| x.my().unwrap_or(false));

        // spawn harvester
        let mut creeps = Creeps::default();
        if let Some(spawn) = self.my_spawns.first() {
            match spawn.spawn_creep(&gen_parts(&[(Part::Carry, 5), (Part::Move, 2)])) {
                Ok(harvester) => creeps.spawning.push(harvester),
                Err(err) => warn!(Error=?err, "Spawn harvester"),
            }
        }

        // create harvest plan
        let harvest = HarvestBehaviour {
            my_spawns: self.my_spawns.clone(),
            creeps,
        };
        plan.insert(Plan::new(
            C::Behaviour::from_any(harvest).unwrap(),
            "harvest",
            1,
            true,
        ));

        // create attack plan
        let attack = AttackBehaviour {
            op_spawns: self.op_spawns.clone(),
            ..AttackBehaviour::default()
        };
        plan.insert(Plan::new(
            C::Behaviour::from_any(attack).unwrap(),
            "attack",
            1,
            true,
        ));
    }

    fn on_pre_run(&mut self, plan: &mut Plan<C>) {
        // get creeps
        let creeps = get_objects_by_prototype(prototypes::CREEP);
        (self.my_creeps, self.op_creeps) = creeps.into_iter().partition(|x| x.my());

        // spawn attack creeps
        if let Some(spawn) = self.my_spawns.first() {
            if let Ok(creep) = spawn.spawn_creep(&self.attack_parts) {
                plan.get_cast_mut::<AttackBehaviour>("attack")
                    .unwrap()
                    .creeps
                    .spawning
                    .push(creep);
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct HarvestBehaviour {
    #[serde(skip)]
    my_spawns: Vec<StructureSpawn>,
    #[serde(skip)]
    creeps: Creeps,
}

impl<C: Config> Behaviour<C> for HarvestBehaviour {
    fn status(&self, _plan: &Plan<C>) -> Option<bool> {
        None
    }

    fn on_run(&mut self, _plan: &mut Plan<C>) {
        self.creeps.update_existing();
        if let Some(spawn) = self.my_spawns.first() {
            // find all cointainers with energy
            let containers = get_objects_by_prototype(prototypes::STRUCTURE_CONTAINER)
                .iter()
                .filter(|x| x.store().get(ResourceType::Energy).unwrap_or(0) > 20)
                .collect::<Array>();

            for creep in &self.creeps.existing {
                if creep.store().get(ResourceType::Energy).unwrap_or(0) == 0 {
                    // harvest from containers
                    if let Some(closest) =
                        creep.find_closest_by_path(&containers, None).map(obj_from)
                    {
                        ok_or_move_to(
                            creep.withdraw(&closest, ResourceType::Energy, None),
                            creep,
                            &closest,
                        );
                    }
                } else {
                    ok_or_move_to(
                        creep.transfer(spawn, ResourceType::Energy, None),
                        creep,
                        spawn,
                    );
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct AttackBehaviour {
    #[serde(skip)]
    op_spawns: Vec<StructureSpawn>,
    #[serde(skip)]
    creeps: Creeps,
}

impl<C: Config> Behaviour<C> for AttackBehaviour {
    fn status(&self, _plan: &Plan<C>) -> Option<bool> {
        None
    }

    fn on_run(&mut self, _plan: &mut Plan<C>) {
        // send creeps to attack opponent
        self.creeps.update_existing();
        if let Some(spawn) = self.op_spawns.first() {
            for creep in &self.creeps.existing {
                ok_or_move_to(creep.attack(spawn), creep, spawn);
            }
        }
    }
}

/*
pub trait Behaviour<C: Config>: Send + Sized + 'static {
    fn status(&self, plan: &Plan<C>) -> Option<bool>;
    fn utility(&self, _plan: &Plan<C>) -> f64 {
        0.
    }
    fn on_entry(&mut self, _plan: &mut Plan<C>) {}
    fn on_exit(&mut self, _plan: &mut Plan<C>) {}
    fn on_pre_run(&mut self, _plan: &mut Plan<C>) {}
    fn on_run(&mut self, _plan: &mut Plan<C>) {}

    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
};
*/
