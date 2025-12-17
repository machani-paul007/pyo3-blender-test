use pyo3::prelude::*;
use pyo3::types::PyModule;
use std::ffi::CString;

fn main() {
    println!("=== PyO3 Blender bpy Test ===\n");
    
    // Initialize Python interpreter
    match Python::attach(|py| {
        println!("✓ Python interpreter initialized");
        println!("  Python version: {}", py.version());
        
        // Test 1: Import built-in modules
        println!("\n--- Test 1: Built-in Modules ---");
        test_builtin_module(py, "math")?;
        test_builtin_module(py, "sys")?;
        test_builtin_module(py, "os")?;
        test_builtin_module(py, "_struct")?;
        test_builtin_module(py, "_posixsubprocess")?;
        
        // Test 2: Import numpy (if available)
        println!("\n--- Test 2: NumPy ---");
        match PyModule::import(py, "numpy") {
            Ok(_) => println!("✓ numpy imported successfully"),
            Err(e) => println!("✗ numpy import failed: {}", e),
        }
        
        // Test 3: Import Blender bpy
        println!("\n--- Test 3: Blender bpy ---");
        match PyModule::import(py, "bpy") {
            Ok(bpy) => {
                println!("✓ bpy imported successfully");
                
                // Try to access bpy.app
                match bpy.getattr("app") {
                    Ok(app) => {
                        println!("✓ bpy.app accessible");
                        
                        // Get Blender version
                        if let Ok(version) = app.getattr("version") {
                            println!("  Blender version: {:?}", version);
                        }
                    }
                    Err(e) => println!("✗ bpy.app access failed: {}", e),
                }
                
                // Try to access bpy.data
                match bpy.getattr("data") {
                    Ok(_) => println!("✓ bpy.data accessible"),
                    Err(e) => println!("✗ bpy.data access failed: {}", e),
                }
            }
            Err(e) => {
                println!("✗ bpy import failed");
                println!("  Error: {}", e);
                
                // Print full traceback
                if let Some(traceback) = e.traceback(py) {
                    if let Ok(tb_str) = traceback.format() {
                        println!("\n  Traceback:\n{}", tb_str);
                    }
                }
            }
        }
        
        // Test 4: Execute Python code that imports math
        println!("\n--- Test 4: Direct Math Import ---");
        let code = CString::new("import math; print(f'math.pi = {math.pi}')").unwrap();
        match py.run(code.as_c_str(), None, None) {
            Ok(_) => println!("✓ Direct math import successful"),
            Err(e) => println!("✗ Direct math import failed: {}", e),
        }
        
        Ok::<(), PyErr>(())
    }) {
        Ok(_) => println!("\n=== All tests completed ==="),
        Err(e) => {
            eprintln!("\n=== Fatal Error ===");
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
}

fn test_builtin_module(py: Python, module_name: &str) -> PyResult<()> {
    match PyModule::import(py, module_name) {
        Ok(_) => {
            println!("✓ {} imported successfully", module_name);
            Ok(())
        }
        Err(e) => {
            println!("✗ {} import failed: {}", module_name, e);
            Err(e)
        }
    }
}
