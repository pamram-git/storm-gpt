//! Depth of the AI's submarines (point 26.3, then point 26.14).
//!
//! Point 26.14 (decision of P of 05/12/2026): the depth of a manned submarine is an engine reflex
//! (`storm_core::engine::subreflex`), for the units of every side under the same rules: launch
//! depth in a strike, deep and quiet under an anti-submarine threat, snorkel, below the layer near
//! surface ships, regular communication windows, patrol depth, within the sea floor. The commander
//! no longer orders depths: it only heard its submarines above 20 m, so one sent deep kept its
//! depth for ever. Everything the choice reads (the unit's mission, the side's picture, the ocean
//! data) is known to the engine; nothing needs the commander's plan. The engine reflex is on by
//! default for the sides of the AI; a doctrine or a scenario may switch it off
//! (`Command::SetSubReflex`, table `[[sub_reflex]]`).
//!
//! What remains here is the state the commanders saved before point 26.14 (depths ordered and
//! their reason), kept so that their saved states still read; it is emptied at the next call.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use storm_core::engine::UnitId;

/// Why a depth was chosen (point 26.3, kept for the saved states).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Reason { Launch, Asw, Snorkel, Layer, LayerAssumed, Hide, Patrol }

/// Last depth ordered to each submarine (m) and its reason (saved with the commander before
/// point 26.14; empty since).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SubAi { pub ordered: BTreeMap<UnitId, (f64, Reason)> }

impl SubAi {
    /// Point 26.14: the depth is the engine's reflex; what an older state held is forgotten.
    pub fn think(&mut self) { self.ordered.clear(); }
}
