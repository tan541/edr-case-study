# EDR Case Study: Detection-Aware Attack

This case study documents a detection-aware evasion technique designed to execute benign software filelessly while bypassing standard EDR indicators on `aarch64 GNU/Linux`.

---

## The rules of engagement
This case study is performed purely for educational and defensive auditing purposes. All payloads run inside simulated/controlled virtualized sandboxes. The execution targets local processes under simulated permissions.

---

## Initial Access

### Writing the payload
We write a simple target payload in Rust that demonstrates successful process hijacking or loading. The payload crate is under the workspace directory (`payload`) and contains a lightweight executable that prints its presence.

### Deliver the payload
The payload executable compiled by standard tools is embedded directly inside the parent agent using Rust's compilation macro:
```rust
const PAYLOAD_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.bin"));
```
This avoids leaving separate files on disk during transport or download phases.

#### Real-world Trigger Vectors (How an Employee triggers this)
In a realistic enterprise security audit, a normal employee is manipulated into executing the loader binary (`agent`) via several standard entryways:
1. **Phishing & Social Engineering**: An employee receives a simulated phishing email posing as internal IT support requesting them to run a "system health check" or "network diagnostic tool". The employee downloads and extracts a zipped archive containing the compiled executable (`agent`), running it directly under user permissions.
2. **Software Supply Chain / Developer Poisoning**: For engineering personnel, this attack can be triggered via **dependency confusion** or compromised open-source libraries. For instance, if a developer imports a compromised library or builds a cloned repository containing a malicious build script (`build.rs`), Cargo will automatically execute the compile-time hooks during `cargo build` or `cargo test` workflows, initiating the loader completely in the background without explicitly running a separate binary.
3. **Internal Tools Hijacking**: Attackers compromise shared network shares, internal Wiki download links, or developer setups to replace a commonly used local utility (e.g., an environment configuration script or deployment helper) with the backdoored loader. When the employee runs their daily tool, the agent executes silently.

### Executing the payload
Executing the payload uses a **fileless execution** approach. Rather than writing the file to disk (which triggers traditional EDR filesystem hooks and static signatures), we allocate a virtual file memory descriptor:
```rust
let fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
```
The raw decrypted bytes are copied directly to this file descriptor. EDR monitors looking for physical file creations will not capture this since the memory exists strictly in RAM.

### Establish command and control
The agent attempts connection to a mock listener port on `127.0.0.1:4444` to establish command and control. The protocol utilizes lightweight headers to confirm connection before completing mock telemetry tasks.

### Evading the memory scanner
The agent avoids scanning by performing two tactics:
1. **XOR Obfuscation**: The embedded payload is stored XOR-encrypted at rest to avoid static file scans.
2. **Secure Memory Scrubbing**: After loading and copying the payload bytes to the file descriptor, the decrypted buffers are filled with zeros to prevent memory scanners (such as YARA engines scanning process memory) from recovering the payload buffer.

---

## Persistence
To survive reboots, the agent targets user-level execution paths, generating a systemd user unit in `~/.config/systemd/user/edr_evasion.service` configured to run target actions on loopback boot:
```ini
[Unit]
Description=EDR Evasion Demo Service
After=network.target

[Service]
ExecStart=/Users/nguyenthanhtan/devel/office/edr-case-study/case-study-1-detection-aware-attack/target/release/agent
Restart=always

[Install]
WantedBy=default.target
```

---

## Reconnaissance
Basic system reconnaissance is gathered safely via reading virtual file information databases:
- **OS Pretty Name**: Parsed from `/etc/os-release`.
- **System Architecture**: Read using CPU descriptors or calling sys-uname attributes.
- **DNS nameserver routing**: Parsed from `/etc/resolv.conf` to scan network targets.

---

## Privilege Escalation

### Getting a list of frequent user
The agent reads `/etc/passwd` to parse all local accounts. UIDs between 1000 and 60000 generally represent regular interactive users.

### Hijacking a file handler
Conceptual auditing is simulated by scanning open descriptors from `/proc/self/fd` to find target handles that have active write access. In realistic attack workflows, attackers leverage existing open sockets or file streams to write raw commands instead of creating new network listeners.

---

## Lateral Movement
The agent scans local host indices to identify target host machines for potential lateral hops:
- Parses `~/.ssh/known_hosts` to discover remote SSH endpoints.
- Scans `/proc/net/arp` to identify active neighboring IPs on the local area network.

---

## File Exfiltration
The agent reads mock sensitive database targets, XORs the content dynamically, and simulates network transmission to the loopback address to demonstrate data transmission without alerting simple string-matching firewalls.

---

## Conclusion

This EDR case study demonstrates that standard endpoint monitors scanning only disk footprints will fail to detect advanced fileless memory injections.

### Reinforcement Strategies to Strengthen EDR:
1. **System Call Hooking**: Monitor and filter calls to `memfd_create` and dynamic linker mappings to block execution from anonymous memory zones.
2. **Behavioral Heuristics**: Detect execution of files directly sourced from `/proc/self/fd/*`. Legitimate programs rarely execute code from proc descriptors.
3. **Environment Auditing**: EDR agents should flag processes attempting debugger trace status checks (`TracerPid` scanning) or excessive runtime sandbox validations.
4. **Network Anomalies**: Flag local user processes spawning persistence hooks in systemd user unit directories.

---

## Deploy & Run Instructions

To deploy and execute this educational case study:

### 1. Install Dependencies
Ensure you have the Rust toolchain installed. If not:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. Build the Project
Navigate to the case study directory and compile:
```bash
cd case-study-1-detection-aware-attack
cargo build --release
```
The custom `build.rs` will automatically compile the payload and embed it into the agent.

### 3. Run the App
Run the agent using Cargo:
```bash
cargo run --bin agent
```
*Note: If run under an interactive debugger or VM with less than 2 cores/2GB RAM, the agent will exit safely due to sandbox detection evasion checks.*
