use std::env;
use std::fs;
use std::path::PathBuf;

const COMMON_CONTROLS_MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
</assembly>
"#;

fn main() {
    #[cfg(target_os = "windows")]
    if let Ok(out_dir) = env::var("OUT_DIR") {
        let out_path = PathBuf::from(out_dir);
        if let Some(target_profile_dir) = out_path.ancestors().nth(3) {
            let manifest_path = target_profile_dir.join("photosorter.exe.manifest");
            let _ = fs::write(manifest_path, COMMON_CONTROLS_MANIFEST);
        }
    }

    tauri_build::build()
}