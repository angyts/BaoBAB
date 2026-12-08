//! Portable input delivery model. No hardware or IPC authority is implied.
//! TODO why do we need something like this? 
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputEvent { pub mask: u16, pub down: bool } // TODO what is a mask and what is a down

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputDelivery {
    Cancelled { overflow: bool }, // so it is actually possible to cancel an input? TODO via an interrupt?
    Button(InputEvent),
}

pub struct InputQueue<const N: usize> { // is there a memory size limit to this queue, can it overflow the memory somehow?
    entries: [Option<InputEvent>; N], // TODO, what does 'N' do? and what does it mean?
    head: usize, // TODO whats a head?
    len: usize, 
    previous: u16, // TODO ?previous, so there can be more than one queue?, linked list?
    armed: bool,
    overflow: bool, // TODO, overflow? how does it?
    cancelled: bool,
}
impl<const N: usize> InputQueue<N> {
    pub const fn new() -> Self { // Default for a new Q item
        Self { 
            entries: [None; N], // TODO oh i understand so there can be multiple entries to a inputqueue, and there can be many instances of an inputqueue, but why???
            head: 0, 
            len: 0, 
            previous: 0, 
            armed: false, 
            overflow: false, 
            cancelled: false 
        }
    }
    /// On focus change or ambiguous input discard pending events and require neutral.
    pub fn reset(&mut self) { // by the way why are these defined as pub fn and not impl ? TODO
        self.entries = [None; N]; self.head = 0; self.len = 0;
        self.previous = 0; self.armed = false; self.cancelled = true;
    }
    /// Clients must discard any in-progress gesture when this is set.
    pub fn take_cancelled(&mut self) -> bool {
        core::mem::replace(&mut self.cancelled, false)
    }
    pub fn take_overflow(&mut self) -> bool {
        core::mem::replace(&mut self.overflow, false)
    }
    pub fn sample(&mut self, mask: u16, ambiguous: bool) { // TODO what does this do?
        if ambiguous || mask & !0x1ff != 0 || mask.count_ones() > 1 {
            self.reset(); return;
        }
        if !self.armed {
            if mask == 0 { self.armed = true; }
            return;
        }
        if mask == self.previous { return; }
        if mask != 0 && self.previous != 0 { self.reset(); return; }
        let event = InputEvent { mask: if mask == 0 { self.previous } else { mask }, down: mask != 0 };
        if self.len == N {
            self.reset(); self.overflow = true; return;
        }
        self.entries[(self.head + self.len) % N] = Some(event);
        self.len += 1; self.previous = mask;
    }
    /// Deliver discontinuities before any subsequent button event.
    /// A consumer must discard its pending confirmation on Cancelled.
    /// TODO what does this mean?
    pub fn next_delivery(&mut self) -> Option<InputDelivery> {
        if self.take_cancelled() {
            return Some(InputDelivery::Cancelled { overflow: self.take_overflow() });
        }
        self.pop().map(InputDelivery::Button)
    }
    pub fn pop(&mut self) -> Option<InputEvent> { 
        if self.len == 0 { return None; }
        let event = self.entries[self.head].take();
        self.head = (self.head + 1) % N; self.len -= 1; event
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ordered_press_release() {
        let mut q = InputQueue::<4>::new();
        q.sample(0,false); q.sample(4,false); q.sample(4,false); q.sample(0,false);
        assert_eq!(q.pop(),Some(InputEvent{mask:4,down:true}));
        assert_eq!(q.pop(),Some(InputEvent{mask:4,down:false}));
        assert_eq!(q.pop(),None);
    }
    #[test] fn overflow_discards_pending_and_requires_neutral() {
        let mut q = InputQueue::<1>::new();
        q.sample(0,false); q.sample(4,false); q.sample(0,false);
        assert!(q.take_overflow()); assert_eq!(q.pop(),None);
        q.sample(8,false); assert_eq!(q.pop(),None);
        q.sample(0,false); q.sample(8,false); assert!(q.pop().is_some());
    }
    #[test] fn focus_reset_drops_old_events_and_held_key() {
        let mut q = InputQueue::<4>::new();
        q.sample(0,false); q.sample(8,false); q.reset();
        q.sample(8,false); assert_eq!(q.pop(),None);
        q.sample(0,false); q.sample(8,false); assert!(q.pop().is_some());
    }
    #[test] fn ambiguous_input_notifies_client_after_delivered_press() {
        let mut q = InputQueue::<4>::new();
        q.sample(0,false); q.sample(8,false);
        assert_eq!(q.pop(),Some(InputEvent{mask:8,down:true}));
        q.sample(9,true);
        assert!(q.take_cancelled());
        assert!(!q.take_cancelled());
        assert_eq!(q.pop(),None);
        q.sample(8,false); q.sample(0,false);
        assert_eq!(q.pop(),None);
    }
    #[test] fn cancellation_precedes_new_events() {
        let mut q = InputQueue::<4>::new();
        q.sample(0,false); q.sample(8,false);
        q.reset();
        q.sample(0,false); q.sample(4,false);
        assert_eq!(q.next_delivery(), Some(InputDelivery::Cancelled { overflow: false }));
        assert_eq!(q.next_delivery(), Some(InputDelivery::Button(InputEvent { mask:4, down:true })));
    }
    #[test] fn zero_capacity_is_safe() {
        let mut q = InputQueue::<0>::new();
        q.sample(0,false); q.sample(1,false); assert!(q.take_overflow());
        assert_eq!(q.pop(),None);
    }
}
