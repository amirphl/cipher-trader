# Indicator numerical parity submodule plan

Freeze reference vectors from the exact Python/NumPy/SciPy/jesse-rust baseline for every indicator, parameter mode, scalar/sequential output, and named field. Store input checksum, dependency versions, platform notes, expected values, NaN mask, and tolerance policy.

Prefer bit-exact comparison for identical algorithms and explicit absolute/relative/ULP tolerances where cross-platform floating behavior requires it. A tolerance must be justified by error analysis, not chosen to make a test pass. Alternative corrected formulas get new versions/names and retain legacy mode through compatibility policy.

Randomized differential sweeps include varying length, strided views, NaNs, negative/zero values where legal, and boundary parameters. Cross-compiler CI detects drift. Rust removal occurs only after every exported kernel and call site has passing vectors and performance acceptance.
