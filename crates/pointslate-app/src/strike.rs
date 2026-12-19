//! Presses a shortcut's keys and lets go of them, whatever goes wrong.

/// Something that takes one key change at a time.
pub trait Keys {
    /// Hands over one change. After an error it isn't known whether it got through.
    fn change(&mut self, key: u32, down: bool) -> Result<(), ()>;
}

/// Presses the keys in order, and releases them in reverse. At the first failure it presses nothing more, and tries
/// once to release every key that may be down. It never touches a key that isn't one of these.
pub fn strike(keys: &[u32], to: &mut impl Keys) -> Result<(), ()> {
    let mut down = Vec::new();
    let mut result = Ok(());
    for &key in keys {
        // Before trying: a press that failed may have got through all the same.
        down.push(key);
        result = to.change(key, true);
        if result.is_err() {
            break;
        }
    }
    while let Some(key) = down.pop() {
        result = result.and(to.change(key, false));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes down what it is told, and fails at the given steps, counted from 0.
    struct Fake {
        fails: fn(usize, usize) -> bool,
        at: usize,
        told: Vec<(u32, bool)>,
    }

    fn try_with(keys: &[u32], at: usize, fails: fn(usize, usize) -> bool) -> (Result<(), ()>, Vec<(u32, bool)>) {
        let mut fake = Fake { fails, at, told: Vec::new() };
        let result = strike(keys, &mut fake);
        (result, fake.told)
    }

    impl Keys for Fake {
        fn change(&mut self, key: u32, down: bool) -> Result<(), ()> {
            let step = self.told.len();
            self.told.push((key, down));
            if (self.fails)(step, self.at) { Err(()) } else { Ok(()) }
        }
    }

    const CHORD: [u32; 3] = [29, 42, 20];

    #[test]
    fn all_goes_well() {
        let (result, told) = try_with(&CHORD, 0, |_, _| false);
        assert_eq!(result, Ok(()));
        assert_eq!(told, [(29, true), (42, true), (20, true), (20, false), (42, false), (29, false)]);
    }

    /// T08: a fault at every key change, once as a hiccup and once for good.
    #[test]
    fn a_fault_at_every_step() {
        for fails in [(|step, at| step == at) as fn(usize, usize) -> bool, |step, at| step >= at] {
            for at in 0..2 * CHORD.len() {
                let (result, told) = try_with(&CHORD, at, fails);
                assert_eq!(result, Err(()), "a fault at step {at} is reported");
                let presses: Vec<u32> = told.iter().filter(|(_, down)| *down).map(|&(key, _)| key).collect();
                let releases: Vec<u32> = told.iter().filter(|(_, down)| !*down).map(|&(key, _)| key).collect();
                assert_eq!(presses, CHORD[..presses.len()], "nothing is pressed twice");
                assert_eq!(presses.len(), CHORD.len().min(at + 1), "nothing is pressed after a fault at step {at}");
                assert_eq!(releases, presses.iter().rev().copied().collect::<Vec<_>>(), "each of them is released once");
                assert!(told.iter().skip_while(|(_, down)| *down).all(|(_, down)| !*down), "no press follows a release");
            }
        }
    }
}
