use cipher_core::build_info;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Check {
    pub name: &'static str,
    pub status: &'static str,
    pub detail: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Build {
    pub compiler: &'static str,
    pub rust_edition: u32,
    pub debug: bool,
}

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub schema: &'static str,
    pub status: &'static str,
    pub product: &'static str,
    pub version: &'static str,
    pub build: Build,
    pub checks: Vec<Check>,
}

#[must_use]
pub fn make_doctor_report() -> DoctorReport {
    let build = build_info();
    let supported = build.rust_edition == 2024;
    DoctorReport {
        schema: "cipher-doctor/2",
        status: if supported { "ok" } else { "error" },
        product: build.product,
        version: build.version,
        build: Build {
            compiler: build.compiler,
            rust_edition: build.rust_edition,
            debug: build.debug,
        },
        checks: vec![
            Check {
                name: "native_build",
                status: "ok",
                detail: "Rust libraries linked successfully",
            },
            Check {
                name: "rust_edition",
                status: if supported { "ok" } else { "error" },
                detail: if supported {
                    "Rust edition 2024 is active"
                } else {
                    "the application was not built with Rust edition 2024"
                },
            },
        ],
    }
}

#[must_use]
pub fn render_human(report: &DoctorReport) -> String {
    let mut output = format!(
        "status: {}\nproduct: {} {}\n",
        report.status, report.product, report.version
    );
    for check in &report.checks {
        output.push_str(&format!(
            "{}: {} — {}\n",
            check.name, check.status, check.detail
        ));
    }
    output
}
