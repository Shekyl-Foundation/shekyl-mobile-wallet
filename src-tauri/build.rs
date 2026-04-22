// Copyright (c) 2026, The Shekyl Foundation
// BSD-3-Clause

// Intentionally minimal. The desktop wallet's build.rs links the C++
// wallet2 static libraries via `shekyl-ffi`; the mobile wallet has no
// C++ dependencies.
fn main() {
    tauri_build::build();
}
