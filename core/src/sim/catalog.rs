use super::{ChickenId, ChickenInfo};
use crate::{Rig, chickens};
use std::sync::LazyLock;

// Breed order comes from the data, then hen, rooster, chick. Keep the rigs
// alive for the entire process so the picker can borrow their names.
static RIGS: LazyLock<Vec<Rig>> = LazyLock::new(|| chickens().iter().map(Rig::new).collect());

pub(super) fn rig(id: ChickenId) -> &'static Rig {
    &RIGS[id.0 as usize]
}

pub(super) static CHICKENS: LazyLock<Vec<ChickenInfo>> = LazyLock::new(|| {
    RIGS.iter()
        .enumerate()
        .map(|(index, rig)| {
            let c = rig.chicken();
            ChickenInfo {
                id: ChickenId(index.try_into().unwrap()),
                name: &c.name,
                breed: &c.breed,
                body: c.body,
            }
        })
        .collect()
});

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static C_CHICKENS: LazyLock<&'static [crate::ffi::FloxxyChickenInfo]> =
    LazyLock::new(|| {
        use std::ffi::CString;
        // The C caller may hold these addresses forever. Allocate just once.
        let string = |s| CString::new(s).unwrap().into_raw().cast_const();
        CHICKENS
            .iter()
            .map(|c| crate::ffi::FloxxyChickenInfo {
                id: c.id,
                name: string(c.name),
                breed: string(c.breed),
                body: c.body,
            })
            .collect::<Vec<_>>()
            .leak()
    });
