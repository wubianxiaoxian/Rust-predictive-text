# Swift FFI Integration Guide

This guide shows how to integrate the Rust predictive system with Swift/macOS applications.

## Overview

The integration uses Foreign Function Interface (FFI) to call Rust code from Swift. This provides:
- ✅ Native performance (no serialization overhead)
- ✅ Type safety at the boundary
- ✅ Memory safety guarantees
- ✅ Easy distribution as a framework

## Architecture

```
┌─────────────────────────────────┐
│    Swift/macOS Application      │
│                                 │
│  ┌───────────────────────────┐ │
│  │  PredictiveSystem.swift   │ │
│  │  (Swift Wrapper)          │ │
│  └───────────┬───────────────┘ │
│              │                  │
└──────────────┼──────────────────┘
               │ C FFI
┌──────────────▼──────────────────┐
│  libpredictive_system.dylib    │
│  (Rust Library)                │
│                                │
│  • Core prediction logic       │
│  • All engines                 │
│  • Learning system             │
│  • RAG system                  │
└────────────────────────────────┘
```

## Step 1: Create FFI Interface in Rust

### Add to `Cargo.toml`

```toml
[lib]
name = "predictive_system"
crate-type = ["cdylib", "rlib"]  # cdylib for FFI
```

### Create `src/ffi.rs`

```rust
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;

// Opaque pointer type for Swift
pub struct CPredictiveSystem {
    system: PredictiveSystem,
    runtime: tokio::runtime::Runtime,
}

// Prediction result for FFI
#[repr(C)]
pub struct CPrediction {
    pub text: *mut c_char,
    pub confidence: f64,
    pub source: *mut c_char,
}

#[repr(C)]
pub struct CPredictionArray {
    pub predictions: *mut CPrediction,
    pub count: usize,
}

// Initialize system
#[no_mangle]
pub extern "C" fn predictive_system_new() -> *mut CPredictiveSystem {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return ptr::null_mut(),
    };

    let system = match PredictiveSystem::new(PredictionConfig::default()) {
        Ok(sys) => sys,
        Err(_) => return ptr::null_mut(),
    };

    Box::into_raw(Box::new(CPredictiveSystem { system, runtime }))
}

// Free system
#[no_mangle]
pub extern "C" fn predictive_system_free(system: *mut CPredictiveSystem) {
    if !system.is_null() {
        unsafe {
            let _ = Box::from_raw(system);
        }
    }
}

// Predict
#[no_mangle]
pub extern "C" fn predictive_system_predict(
    system: *mut CPredictiveSystem,
    input: *const c_char,
    app_name: *const c_char,
) -> *mut CPredictionArray {
    if system.is_null() || input.is_null() {
        return ptr::null_mut();
    }

    let system = unsafe { &mut *system };
    let input_str = unsafe {
        match CStr::from_ptr(input).to_str() {
            Ok(s) => s,
            Err(_) => return ptr::null_mut(),
        }
    };

    let mut context = Context::default();
    if !app_name.is_null() {
        let app_str = unsafe {
            match CStr::from_ptr(app_name).to_str() {
                Ok(s) => s,
                Err(_) => return ptr::null_mut(),
            }
        };
        context.application = Some(app_str.to_string());
    }

    let predictions = match system.runtime.block_on(
        system.system.predict(input_str, &context)
    ) {
        Ok(preds) => preds,
        Err(_) => return ptr::null_mut(),
    };

    // Convert to C-compatible format
    let mut c_predictions: Vec<CPrediction> = predictions
        .into_iter()
        .map(|p| CPrediction {
            text: CString::new(p.text).unwrap().into_raw(),
            confidence: p.confidence,
            source: CString::new(p.source).unwrap().into_raw(),
        })
        .collect();

    let count = c_predictions.len();
    let ptr = c_predictions.as_mut_ptr();
    std::mem::forget(c_predictions);

    Box::into_raw(Box::new(CPredictionArray {
        predictions: ptr,
        count,
    }))
}

// Learn
#[no_mangle]
pub extern "C" fn predictive_system_learn(
    system: *mut CPredictiveSystem,
    input: *const c_char,
) -> bool {
    if system.is_null() || input.is_null() {
        return false;
    }

    let system = unsafe { &mut *system };
    let input_str = unsafe {
        match CStr::from_ptr(input).to_str() {
            Ok(s) => s,
            Err(_) => return false,
        }
    };

    let context = Context::default();
    system.runtime.block_on(
        system.system.learn(input_str, None, &context)
    ).is_ok()
}

// Free prediction array
#[no_mangle]
pub extern "C" fn predictive_system_free_predictions(
    array: *mut CPredictionArray,
) {
    if array.is_null() {
        return;
    }

    unsafe {
        let array = Box::from_raw(array);
        let predictions = Vec::from_raw_parts(
            array.predictions,
            array.count,
            array.count,
        );

        for pred in predictions {
            if !pred.text.is_null() {
                let _ = CString::from_raw(pred.text);
            }
            if !pred.source.is_null() {
                let _ = CString::from_raw(pred.source);
            }
        }
    }
}
```

### Build the dynamic library

```bash
cargo build --release
# Output: target/release/libpredictive_system.dylib
```

## Step 2: Create Swift Wrapper

### `PredictiveSystem.swift`

```swift
import Foundation

/// Prediction result
public struct Prediction {
    public let text: String
    public let confidence: Double
    public let source: String
}

/// Swift wrapper for Rust predictive system
public class PredictiveSystem {
    private var handle: OpaquePointer?

    public init?() {
        handle = predictive_system_new()
        guard handle != nil else {
            return nil
        }
    }

    deinit {
        if let handle = handle {
            predictive_system_free(handle)
        }
    }

    /// Get predictions for input text
    public func predict(_ input: String, application: String? = nil) -> [Prediction] {
        guard let handle = handle else { return [] }

        let inputCString = input.cString(using: .utf8)!
        let appCString = application?.cString(using: .utf8)

        guard let arrayPtr = inputCString.withUnsafeBufferPointer({ inputPtr in
            if let appCString = appCString {
                return appCString.withUnsafeBufferPointer { appPtr in
                    predictive_system_predict(handle, inputPtr.baseAddress, appPtr.baseAddress)
                }
            } else {
                return predictive_system_predict(handle, inputPtr.baseAddress, nil)
            }
        }) else {
            return []
        }

        defer {
            predictive_system_free_predictions(arrayPtr)
        }

        let array = arrayPtr.pointee
        guard array.count > 0 else { return [] }

        var predictions: [Prediction] = []
        for i in 0..<array.count {
            let pred = array.predictions.advanced(by: i).pointee

            let text = String(cString: pred.text)
            let source = String(cString: pred.source)

            predictions.append(Prediction(
                text: text,
                confidence: pred.confidence,
                source: source
            ))
        }

        return predictions
    }

    /// Learn from user input
    public func learn(_ input: String) -> Bool {
        guard let handle = handle else { return false }

        return input.withCString { inputPtr in
            predictive_system_learn(handle, inputPtr)
        }
    }
}

// C function declarations
@_silgen_name("predictive_system_new")
func predictive_system_new() -> OpaquePointer?

@_silgen_name("predictive_system_free")
func predictive_system_free(_: OpaquePointer)

@_silgen_name("predictive_system_predict")
func predictive_system_predict(
    _: OpaquePointer,
    _: UnsafePointer<CChar>,
    _: UnsafePointer<CChar>?
) -> UnsafeMutablePointer<CPredictionArray>?

@_silgen_name("predictive_system_learn")
func predictive_system_learn(
    _: OpaquePointer,
    _: UnsafePointer<CChar>
) -> Bool

@_silgen_name("predictive_system_free_predictions")
func predictive_system_free_predictions(_: UnsafeMutablePointer<CPredictionArray>)

// C structures
struct CPrediction {
    let text: UnsafeMutablePointer<CChar>
    let confidence: Double
    let source: UnsafeMutablePointer<CChar>
}

struct CPredictionArray {
    let predictions: UnsafeMutablePointer<CPrediction>
    let count: Int
}
```

## Step 3: Usage in Swift

### Basic Usage

```swift
import Cocoa

class AutocompleteManager {
    private let predictiveSystem: PredictiveSystem

    init?() {
        guard let system = PredictiveSystem() else {
            return nil
        }
        self.predictiveSystem = system
    }

    func getPredictions(for input: String, in app: String) -> [Prediction] {
        return predictiveSystem.predict(input, application: app)
    }

    func learn(text: String) {
        _ = predictiveSystem.learn(text)
    }
}

// Usage example
if let manager = AutocompleteManager() {
    // Get predictions
    let predictions = manager.getPredictions(for: "hel", in: "Mail")

    for prediction in predictions {
        print("\(prediction.text) (\(prediction.confidence))")
    }

    // Learn from user input
    manager.learn(text: "hello world")
}
```

### Integration with macOS Accessibility

```swift
import Cocoa
import ApplicationServices

class SystemWideAutocomplete: NSObject {
    private let predictiveSystem: PredictiveSystem
    private var eventTap: CFMachPort?

    init?() {
        guard let system = PredictiveSystem() else {
            return nil
        }
        self.predictiveSystem = system
        super.init()
        setupAccessibility()
    }

    private func setupAccessibility() {
        // Request accessibility permissions
        let options: NSDictionary = [
            kAXTrustedCheckOptionPrompt.takeUnretainedValue(): true
        ]
        let trusted = AXIsProcessTrustedWithOptions(options)

        guard trusted else {
            print("Accessibility permissions required")
            return
        }

        // Create event tap for keyboard events
        let eventMask = (1 << CGEventType.keyDown.rawValue)

        eventTap = CGEvent.tapCreate(
            tap: .cgSessionEventTap,
            place: .headInsertEventTap,
            options: .defaultTap,
            eventsOfInterest: CGEventMask(eventMask),
            callback: { proxy, type, event, refcon in
                let autocomplete = Unmanaged<SystemWideAutocomplete>
                    .fromOpaque(refcon!)
                    .takeUnretainedValue()
                return autocomplete.handleKeyEvent(proxy: proxy, type: type, event: event)
            },
            userInfo: Unmanaged.passUnretained(self).toOpaque()
        )

        if let eventTap = eventTap {
            let runLoopSource = CFMachPortCreateRunLoopSource(
                kCFAllocatorDefault,
                eventTap,
                0
            )
            CFRunLoopAddSource(
                CFRunLoopGetCurrent(),
                runLoopSource,
                .commonModes
            )
            CGEvent.tapEnable(tap: eventTap, enable: true)
        }
    }

    private func handleKeyEvent(
        proxy: CGEventTapProxy,
        type: CGEventType,
        event: CGEvent
    ) -> Unmanaged<CGEvent>? {
        // Get current text input
        if let currentApp = NSWorkspace.shared.frontmostApplication {
            let appName = currentApp.localizedName ?? "Unknown"

            // Extract typed text (simplified - would need more logic)
            if let text = getTypedText() {
                let predictions = predictiveSystem.predict(text, application: appName)

                if !predictions.isEmpty {
                    showPredictions(predictions)
                }
            }
        }

        return Unmanaged.passRetained(event)
    }

    private func getTypedText() -> String? {
        // Implementation to get current text context
        // This would use AXUIElement to read text from focused element
        return nil // Placeholder
    }

    private func showPredictions(_ predictions: [Prediction]) {
        // Show prediction UI overlay
        // Implementation would create a floating window with suggestions
    }
}
```

### SwiftUI Integration

```swift
import SwiftUI

struct PredictiveTextView: View {
    @StateObject private var viewModel = PredictiveTextViewModel()
    @State private var text: String = ""

    var body: some View {
        VStack {
            TextField("Type something...", text: $text)
                .textFieldStyle(RoundedBorderTextFieldStyle())
                .onChange(of: text) { newValue in
                    viewModel.updatePredictions(for: newValue)
                }

            if !viewModel.predictions.isEmpty {
                PredictionsListView(
                    predictions: viewModel.predictions,
                    onSelect: { prediction in
                        text = prediction.text
                        viewModel.learn(text: text)
                    }
                )
            }
        }
        .padding()
    }
}

class PredictiveTextViewModel: ObservableObject {
    @Published var predictions: [Prediction] = []
    private let system: PredictiveSystem

    init() {
        self.system = PredictiveSystem()!
    }

    func updatePredictions(for input: String) {
        guard !input.isEmpty else {
            predictions = []
            return
        }

        let appName = NSWorkspace.shared.frontmostApplication?.localizedName
        predictions = system.predict(input, application: appName)
    }

    func learn(text: String) {
        _ = system.learn(text)
    }
}
```

## Step 4: Build & Distribution

### Create Framework

1. **Create Xcode Framework target**
2. **Add Rust library**:
   ```bash
   # Copy dylib to framework
   cp target/release/libpredictive_system.dylib \
      MyFramework.framework/Versions/A/
   ```

3. **Set library load path**:
   ```bash
   install_name_tool -id @rpath/libpredictive_system.dylib \
       libpredictive_system.dylib
   ```

### Distribution

```
MyAutocomplete.framework/
├── Versions/
│   └── A/
│       ├── MyAutocomplete (Swift code)
│       ├── libpredictive_system.dylib (Rust library)
│       ├── Headers/
│       └── Resources/
└── MyAutocomplete -> Versions/Current/MyAutocomplete
```

## Performance Considerations

1. **Minimize FFI calls**: Batch operations when possible
2. **Use callbacks**: For async operations
3. **Memory management**: Ensure proper cleanup
4. **Threading**: Rust handles concurrency internally

## Security

1. **Sandbox compatibility**: Framework works in sandboxed apps
2. **Hardened runtime**: Compatible with macOS security features
3. **Code signing**: Sign both Swift framework and Rust library

## Troubleshooting

### Library not found
```bash
otool -L libpredictive_system.dylib
install_name_tool -id @rpath/libpredictive_system.dylib libpredictive_system.dylib
```

### Accessibility permissions
Request in Info.plist:
```xml
<key>NSAppleEventsUsageDescription</key>
<string>This app needs to monitor keyboard input for predictions</string>
```

## Complete Example Project

See `examples/macos-integration/` for a complete working example.

## Best Practices

1. ✅ Always check for null pointers
2. ✅ Free allocated memory
3. ✅ Handle errors gracefully
4. ✅ Use proper synchronization
5. ✅ Test memory leaks with Instruments

## Next Steps

- Implement persistent storage
- Add real-time sync
- Optimize for battery life
- Add analytics
- Implement A/B testing

## Resources

- [Swift FFI Documentation](https://developer.apple.com/documentation/swift/c-interoperability)
- [Rust FFI Guide](https://doc.rust-lang.org/nomicon/ffi.html)
- [macOS Accessibility API](https://developer.apple.com/documentation/accessibility)
