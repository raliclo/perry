//! The strings objects of tagged templates: one for each site of a function,
//! for as long as the function's code lives.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// The objects of one function, by the address of the template in its AST.
#[derive(Default)]
pub(crate) struct Templates(RefCell<HashMap<usize, Rc<Cell<u64>>>>);

crate::perry_thread_local! {
    /// The objects of every function whose code lives, for the collector.
    static OBJECTS: RefCell<Vec<Weak<Cell<u64>>>> = const { RefCell::new(Vec::new()) };
}

impl Templates {
    pub(super) fn get(&self, site: usize) -> Option<f64> {
        let objects = self.0.borrow();
        objects.get(&site).map(|slot| f64::from_bits(slot.get()))
    }

    pub(super) fn keep(&self, site: usize, strings: f64) {
        let slot = Rc::new(Cell::new(strings.to_bits()));
        OBJECTS.with(|objects| objects.borrow_mut().push(Rc::downgrade(&slot)));
        self.0.borrow_mut().insert(site, slot);
    }
}

/// Mark and rewrite the objects of living code; forget those of dead code.
pub(super) fn scan_templates_mut(visitor: &mut crate::gc::RuntimeRootVisitor<'_>) {
    OBJECTS.with(|objects| {
        objects.borrow_mut().retain(|slot| {
            let Some(slot) = slot.upgrade() else {
                return false;
            };
            let mut bits = slot.get();
            visitor.visit_nanbox_u64_slot(&mut bits);
            slot.set(bits);
            true
        });
    });
}
