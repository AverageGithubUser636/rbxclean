# Release checklist / Чек-лист выпуска

1. Clean build from the tagged sources (`cargo build --release --locked`), then `sha256sum target/release/rbxclean.exe > SHA256SUMS`
   (PowerShell: `Get-FileHash -Algorithm SHA256`). Publish the hashes next to the download.
2. Upload `rbxclean.exe` and the release zip to https://www.virustotal.com before publishing; keep the report links in the release notes.
   A few detections out of ~70 engines on an unsigned system-cleanup tool are common; check which engines and what they name.
3. If an engine flags it, submit the file as a false positive on that vendor's site
   (Microsoft Defender: Microsoft Security Intelligence submission portal), then re-scan after they update.
4. Reduce triggers:
   - Publish the source (GitHub release with tag + SHA256) and keep VERSIONINFO, icon and manifest identical between releases.
   - No packers (UPX etc.). Build from the same flags every time.
   - Code signing is the strongest remedy (Authenticode certificate, or a free OSS signing program such as SignPath Foundation if accepted).
     A new certificate still needs reputation time (SmartScreen).
   - Optional code change, not done yet: the Store removal calls `powershell -ExecutionPolicy Bypass`; dropping `Bypass` removes a common heuristic trigger.
5. Do not ship builds from a machine with other tools running; scan the final zip once more.
