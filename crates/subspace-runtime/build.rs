// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
fn main() {
    #[cfg(feature = "std")]
    {
        substrate_wasm_builder::WasmBuilder::new()
            .with_current_project()
            .export_heap_base()
            .import_memory()
            .build();
    }
}
