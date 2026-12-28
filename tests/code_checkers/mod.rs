// Take a look at the license at the top of the repository in the LICENSE file.

mod docs;
mod headers;
mod signals;
mod utils;

use std::path::Path;
use utils::TestResult;

/// Source directories shared by the checkout and the published crate.
const SOURCE_DIRS: &[&str] = &["src", "tests", "examples"];

type SourceCheck = fn(&str, &Path) -> TestResult;

const CHECKS: &[(SourceCheck, &[&str])] = &[
    (headers::check_license_header, SOURCE_DIRS),
    (signals::check_signals, &["src"]),
    (docs::check_docs, &["src"]),
];

fn handle_tests(res: &mut [TestResult]) {
    utils::read_dirs(SOURCE_DIRS, &mut |p: &Path, c: &str| {
        if let Some(first) = p.iter().next().and_then(|first| first.to_str()) {
            for (result, (check, filter)) in res.iter_mut().zip(CHECKS) {
                if filter.contains(&first) {
                    *result += check(c, p);
                }
            }
        }
    });
}

#[test]
fn code_checks() {
    let mut res = Vec::new();

    for _ in CHECKS {
        res.push(TestResult {
            nb_tests: 0,
            nb_errors: 0,
        });
    }

    handle_tests(&mut res);

    for r in res {
        assert_eq!(r.nb_errors, 0);
        assert_ne!(r.nb_tests, 0);
    }
}
