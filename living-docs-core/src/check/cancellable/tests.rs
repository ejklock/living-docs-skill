use super::super::compile;
use super::*;
use crate::test_support::MapStore;
use std::cell::RefCell;
use std::fs;

const ROOT_INDEX: &str = "# Index\n";

struct Bundle(PathBuf);

impl Bundle {
    fn new(label: &str, with_root_index: bool) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock after the epoch")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("living-docs-cancel-{label}-{nanos}"));
        fs::create_dir_all(&root).expect("create scratch bundle");
        if with_root_index {
            fs::write(root.join("index.md"), ROOT_INDEX).expect("write root index");
        }
        Self(root)
    }

    fn store(&self) -> MapStore {
        let files = [(self.0.join("index.md"), ROOT_INDEX)];
        MapStore {
            files: files.map(|(p, t)| (p, t.to_owned())).into(),
        }
    }

    fn run(&self, cancel: &AtomicBool, passes: &[Pass]) -> Result<usize, Stopped> {
        let mut reporter = Reporter::new();
        let options = (false, true);
        run_passes(
            &self.store(),
            &self.0,
            &mut reporter,
            options,
            cancel,
            passes,
        )
    }
}

impl Drop for Bundle {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

thread_local! {
    static STOP: AtomicBool = const { AtomicBool::new(false) };
    static RAN: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

fn first_pass(_: &mut Run, _: &mut Reporter) {
    RAN.with_borrow_mut(|ran| ran.push("first"));
}

fn raising_pass(_: &mut Run, _: &mut Reporter) {
    RAN.with_borrow_mut(|ran| ran.push("raising"));
    STOP.with(|stop| stop.store(true, Ordering::SeqCst));
}

fn last_pass(_: &mut Run, _: &mut Reporter) {
    RAN.with_borrow_mut(|ran| ran.push("last"));
}

#[test]
fn a_flag_raised_before_the_run_starts_no_pass() {
    let bundle = Bundle::new("before", true);
    let flag = AtomicBool::new(true);

    let outcome = bundle.run(&flag, &[first_pass]);

    assert!(matches!(outcome, Err(Stopped)));
    assert!(RAN.with_borrow(Vec::is_empty));
}

#[test]
fn a_flag_raised_during_a_pass_runs_no_later_pass() {
    let bundle = Bundle::new("passes", true);

    let outcome = STOP.with(|stop| bundle.run(stop, &[first_pass, raising_pass, last_pass]));

    assert!(matches!(outcome, Err(Stopped)));
    assert_eq!(RAN.with_borrow(Clone::clone), ["first", "raising"]);
}

#[test]
fn a_flag_never_raised_runs_every_pass_in_order() {
    let bundle = Bundle::new("every", true);

    let outcome = bundle.run(&AtomicBool::new(false), &[first_pass, last_pass]);

    assert!(matches!(outcome, Ok(1)));
    assert_eq!(RAN.with_borrow(Clone::clone), ["first", "last"]);
}

#[test]
fn a_flag_never_raised_returns_the_report_compile_returns() {
    for with_root_index in [true, false] {
        let bundle = Bundle::new("never", with_root_index);
        let flag = AtomicBool::new(false);
        let store = bundle.store();

        let expected = compile(&store, &bundle.0, false).expect("bundle exists");
        let outcome = compile_cancellable(&store, &bundle.0, false, &flag);

        let Some(Checked::Report(report)) = outcome else {
            panic!("a run nothing cancelled must finish with a report");
        };
        assert_eq!(
            serde_json::to_value(&report).expect("report serializes"),
            serde_json::to_value(&expected).expect("report serializes")
        );
        assert_eq!(report.ok, with_root_index);
    }
}

#[test]
fn a_missing_bundle_returns_none() {
    let flag = AtomicBool::new(false);
    let store = MapStore {
        files: Default::default(),
    };
    let missing = std::env::temp_dir().join("living-docs-cancel-absent-bundle");

    assert!(compile_cancellable(&store, &missing, false, &flag).is_none());
}
