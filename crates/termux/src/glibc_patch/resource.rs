//! The `Dscar.Termux/GlibcPatch` resource's shell: it reads the binary's
//! interpreter and finds the loader `plan` compares it with, and runs
//! `grun -c` when the plan says to, reaching outside the process through
//! `Effects`.

use crate::glibc_patch::effects::Effects;
use crate::glibc_patch::error::Error;
use crate::glibc_patch::instance::Instance;
use crate::glibc_patch::{loader, plan};
use dscar_resource::{Resource, Tested};
use std::path::{Path, PathBuf};

/// The resource: one binary patched for glibc-runner, as `Instance`
/// describes, reaching outside the process through `effects`.
pub struct GlibcPatch<E> {
    effects: E,
}

impl<E: Effects> GlibcPatch<E> {
    /// The resource, acting through `effects`.
    pub fn new(effects: E) -> Self {
        Self { effects }
    }

    /// The loader glibc-runner installs for this machine.
    ///
    /// # Errors
    ///
    /// When the prefix is unknown, or glibc-runner ships no loader for the
    /// machine.
    fn loader(&self) -> Result<PathBuf, Error> {
        let prefix = self.effects.prefix()?;
        loader(&prefix, self.effects.arch())
    }

    /// The binary as it stands now: the interpreter it names, and whether
    /// that is `loader`.
    ///
    /// # Errors
    ///
    /// When it can't be read, or is statically linked.
    fn observe(&self, instance: &Instance, loader: &Path) -> Result<(String, bool), Error> {
        let named = self.effects.interpreter(&instance.path)?;
        let interpreter = plan::dynamic(&instance.path, named)?;
        let patched = plan::patched(&interpreter, loader);
        Ok((interpreter, patched))
    }
}

impl<E: Effects> Resource for GlibcPatch<E> {
    type Instance = Instance;
    type Error = Error;

    const TYPE: &'static str = "Dscar.Termux/GlibcPatch";
    const DESCRIPTION: &'static str = "One glibc binary, its ELF interpreter pointed at glibc-runner's loader, as grun -c patches it.";
    const HANDLES_EXIST: bool = false;
    const IMPLEMENTS_PRETEST: bool = true;

    fn get(&self, instance: &Instance) -> Result<Instance, Error> {
        let (interpreter, _) = self.observe(instance, &self.loader()?)?;
        Ok(instance.actual(interpreter))
    }

    fn test(&self, instance: &Instance) -> Result<Tested<Instance>, Error> {
        let (interpreter, patched) = self.observe(instance, &self.loader()?)?;
        Ok(Tested {
            state: instance.actual(interpreter),
            in_desired_state: patched,
        })
    }

    fn set(&self, instance: &Instance) -> Result<Instance, Error> {
        let loader = self.loader()?;
        if !self.observe(instance, &loader)?.1 {
            self.effects.grun(&instance.path)?;
        }
        let (interpreter, _) = self.observe(instance, &loader)?;
        plan::verify(&instance.path, &interpreter, &loader)?;
        Ok(instance.actual(interpreter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glibc_patch::Interpreter;
    use std::cell::{Cell, RefCell};

    /// Effects on an aarch64 machine under the prefix `/usr`, with a binary
    /// naming `names`, whose `grun -c` leaves it naming `patches_to`, and
    /// counts its runs.
    struct Fake {
        names: RefCell<Interpreter>,
        patches_to: String,
        grun_runs: Cell<usize>,
        arch: &'static str,
    }

    const LOADER: &str = "/usr/glibc/lib/ld-linux-aarch64.so.1";

    impl Fake {
        fn naming(interpreter: &str) -> Self {
            Self {
                names: RefCell::new(Interpreter::Dynamic(interpreter.to_owned())),
                patches_to: LOADER.to_owned(),
                grun_runs: Cell::new(0),
                arch: "aarch64",
            }
        }
    }

    impl Effects for &Fake {
        fn prefix(&self) -> Result<PathBuf, Error> {
            Ok(PathBuf::from("/usr"))
        }

        fn arch(&self) -> &str {
            self.arch
        }

        fn interpreter(&self, _path: &Path) -> Result<Interpreter, Error> {
            Ok(self.names.borrow().clone())
        }

        fn grun(&self, _path: &Path) -> Result<(), Error> {
            self.grun_runs.set(self.grun_runs.get() + 1);
            *self.names.borrow_mut() = Interpreter::Dynamic(self.patches_to.clone());
            Ok(())
        }
    }

    fn instance() -> Instance {
        Instance {
            path: PathBuf::from("/usr/bin/tool"),
            interpreter: None,
        }
    }

    #[test]
    fn sets_nothing_on_a_binary_naming_the_loader() {
        let fake = Fake::naming(LOADER);
        let _ = GlibcPatch::new(&fake).set(&instance());
        assert_eq!(fake.grun_runs.get(), 0);
    }

    #[test]
    fn reports_the_loader_once_grun_patched_the_binary() {
        let fake = Fake::naming("/lib/ld-linux-aarch64.so.1");
        let actual = GlibcPatch::new(&fake).set(&instance());
        assert_eq!(
            actual.expect("a state").interpreter.as_deref(),
            Some(LOADER)
        );
    }

    #[test]
    fn fails_when_grun_leaves_another_interpreter() {
        let fake = Fake {
            patches_to: "/lib/ld.so".to_owned(),
            ..Fake::naming("/lib/ld.so")
        };
        let actual = GlibcPatch::new(&fake).set(&instance());
        assert!(matches!(actual, Err(Error::Unpatched { .. })));
    }

    #[test]
    fn tests_a_binary_naming_another_interpreter_as_out_of_state() {
        let fake = Fake::naming("/lib/ld.so");
        let in_desired_state = GlibcPatch::new(&fake)
            .test(&instance())
            .expect("test")
            .in_desired_state;
        assert!(!in_desired_state);
    }

    #[test]
    fn refuses_a_statically_linked_binary() {
        let fake = Fake::naming(LOADER);
        *fake.names.borrow_mut() = Interpreter::Static;
        assert!(matches!(
            GlibcPatch::new(&fake).get(&instance()),
            Err(Error::StaticallyLinked { .. })
        ));
    }

    #[test]
    fn refuses_a_machine_glibc_runner_has_no_loader_for() {
        let fake = Fake {
            arch: "x86_64",
            ..Fake::naming(LOADER)
        };
        assert!(matches!(
            GlibcPatch::new(&fake).get(&instance()),
            Err(Error::NoLoader { arch }) if arch == "x86_64"
        ));
    }
}
