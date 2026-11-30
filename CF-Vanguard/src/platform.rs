//! macOS window icons need native multi-resolution images rather than Miniquad's 64 px slot.

use std::path::{Path, PathBuf};

/// Prefer packaged resources next to the executable over development fallbacks.
/// This does not depend on the directory a shortcut or desktop launcher starts in.
pub(crate) fn resource_roots(
    executable: Option<&Path>,
    project_root: &Path,
    working_directory: Option<&Path>,
) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(directory) = executable.and_then(Path::parent) {
        candidates.push(directory.to_owned());
        if directory.file_name().is_some_and(|name| name == "MacOS") {
            if let Some(contents) = directory.parent() {
                candidates.push(contents.join("Resources"));
            }
        }
        if let Some(target) = directory
            .ancestors()
            .find(|path| path.file_name().is_some_and(|name| name == "target"))
        {
            if let Some(checkout) = target.parent() {
                candidates.push(checkout.to_owned());
            }
        }
    }
    candidates.push(project_root.to_owned());
    candidates.extend(working_directory.map(Path::to_owned));
    let mut roots = Vec::new();
    for candidate in candidates {
        if !roots.contains(&candidate) {
            roots.push(candidate);
        }
    }
    roots
}

#[cfg(target_os = "macos")]
pub fn install_application_icon() {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    // Called on Macroquad's main/UI thread after Cocoa has created NSApplication.
    // NSData copies the embedded bytes; NSImage owns its decoded ICNS representations.
    unsafe {
        let pool: *mut Object = msg_send![class!(NSAutoreleasePool), new];
        let bytes = include_bytes!("../assets/branding/AppIcon.icns");
        let data: *mut Object =
            msg_send![class!(NSData), dataWithBytes: bytes.as_ptr() length: bytes.len()];
        let allocated: *mut Object = msg_send![class!(NSImage), alloc];
        let image: *mut Object = msg_send![allocated, initWithData: data];
        if !image.is_null() {
            let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
            let _: () = msg_send![app, setApplicationIconImage: image];
            let _: () = msg_send![image, release];
        }
        let _: () = msg_send![pool, drain];
    }
}

#[cfg(not(target_os = "macos"))]
pub fn install_application_icon() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_resources_take_priority_over_checkout_and_working_directory() {
        for filename in ["vanguard_story", "vanguard_story.exe"] {
            let package = Path::new("relocated demo");
            let executable = package.join(filename);
            let roots = resource_roots(
                Some(&executable),
                Path::new("old-checkout"),
                Some(Path::new("unrelated-working-directory")),
            );
            assert_eq!(
                roots,
                [
                    package,
                    Path::new("old-checkout"),
                    Path::new("unrelated-working-directory")
                ]
            );
        }
    }

    #[test]
    fn mac_bundle_and_moved_cargo_checkout_remain_discoverable() {
        let bundle = Path::new("Demo.app").join("Contents");
        let executable = bundle.join("MacOS/vanguard_story");
        let roots = resource_roots(Some(&executable), Path::new("checkout"), None);
        assert_eq!(roots[1], bundle.join("Resources"));
        let checkout = Path::new("moved-checkout");
        let executable = checkout.join("target/some-target/release/vanguard_story");
        let roots = resource_roots(Some(&executable), Path::new("old-checkout"), Some(checkout));
        assert_eq!(roots[1], checkout);
        assert_eq!(
            roots
                .iter()
                .filter(|root| root.as_path() == checkout)
                .count(),
            1
        );
    }
}
