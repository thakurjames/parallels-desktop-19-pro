<h1 align="center">Parallels Desktop 19 Pro - macOS and Linux Virtualization for Windows 10/11</h1>

<p align="center"><i>Parallels Desktop 19 Pro runs full macOS and Linux virtual machines side by side with the Windows desktop, letting you launch apps from both systems, share files, clipboard, and printers, and move between them without rebooting. This page documents requirements, configuration paths, settings, shortcuts, the prlctl CLI, and fixes for the issues Windows administrators hit most often.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0969da?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Parallels Desktop 19 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://thakurjames.github.io/parallels-desktop-19-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Parallels Desktop 19 Pro is a hypervisor front end for Windows that boots and manages macOS and Linux guests on Intel and Apple silicon class hardware, with a shared integration layer for applications, devices, and storage. It targets developers, QA engineers, and power users who need more than one operating system reachable from a single taskbar.

### What It Does

The product creates and runs virtual machines, exposes guest applications directly in the Windows shell through the shared applications bridge, and keeps clipboard, drag and drop, and printers synchronized across the host and guest boundary in real time.

### Who It Is For

The Pro edition adds roles and permissions, remote VM access, headless VM execution, and automation via the `prlctl` command-line tool, which makes it suitable for Windows-based admins managing build, test, and demonstration environments.

### What Ships in the Build

The installer bundles the Parallels Desktop launcher, the `prlctl` CLI under the application folder, the guest Parallels Tools ISO, a network/device driver set, and the shared tools tray agent. A license key is required to activate Pro capabilities after installation.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 version 21H2 (64-bit) | Windows 11 23H2 or later, fully patched |
| CPU | 1.6 GHz dual-core with VT-x/AMD-V enabled | 4+ physical cores, 3.0 GHz or faster, VT-x and nested virtualization enabled |
| RAM | 12 GB system memory (8 GB host + 4 GB guest) | 32 GB or more for concurrent macOS and Linux guests |
| GPU or display | DirectX 11 capable GPU, 1280x800 | Dedicated GPU with 4 GB VRAM, 1920x1080 or higher |
| Storage | 60 GB free for the app plus one VM image | NVMe SSD with 256 GB free for multiple VM images and snapshots |
| Virtualization | Intel VT-x/EPT or AMD-V/RVI exposed in firmware | Hyper-V and Windows Hypervisor Platform enabled alongside the Parallels hypervisor |

## Key Features

* **Shared Applications** , surfaces guest macOS and Linux apps in the Windows Start menu and taskbar so they launch beside native programs.
* **Coherence view** , hides the guest desktop and windows chrome so guest windows behave like ordinary Windows windows.
* **Cross-system clipboard and drag and drop** , moves text, images, and files between host and guest using a single shared buffer.
* **Snapshot manager** , captures VM state before upgrades and rolls back in one action from the toolbar or CLI.
* **Headless VM execution** , starts and stops guests without a UI window, suited to scheduled builds and remote test machines.
* **Roles and permissions** , assigns per-user VM access and admin policy for shared workstations.
* **Remote VM access** , connects to VMs hosted on other Parallels machines over the network from the same console.
* **prlctl automation** , scripts VM lifecycle, device attachment, and IP discovery from PowerShell or batch files.

## Configuration

### Configuration files and folders

| Path | Purpose |
| --- | --- |
| `%PROGRAMDATA%\Parallels\Parallels Desktop` | Machine-wide licensing, network, and host configuration data for all users |
| `%LOCALAPPDATA%\Parallels\Parallels Desktop` | Per-user preferences, VM catalog cache, and UI state |
| `%APPDATA%\Parallels\Parallels Desktop` | Roaming user settings including shared applications and clipboard preferences |
| `%USERPROFILE%\Parallels` | Default store location for `.pvm` VM bundles, snapshots, and disk images |
| `%LOCALAPPDATA%\Parallels\Parallels Desktop\Logs` | Per-user session logs used when diagnosing guest integration failures |
| `%PROGRAMDATA%\Parallels\Parallels Desktop\Logs` | Host service and hypervisor logs covering driver and network behavior |

### Key settings

| Setting | Default | Notes |
| --- | --- | --- |
| Shared clipboard | On, bidirectional | Can be limited to host-to-guest or disabled per VM for security |
| Shared applications | On | Toggle in VM configuration; requires Parallels Tools installed in the guest |
| Start in Coherence mode | Off | Enabled per VM to hide the guest desktop on launch |
| Update channel | Stable | Switch to Release Candidate or Beta in Preferences, Updates |
| Auto-start VM on login | Off | Opt in per VM in configuration, Startup and Shutdown |
| Telemetry and usage reporting | On | Disable in Preferences, Privacy for air-gapped or regulated hosts |
| Log verbosity | Standard | Raise to Verbose in Preferences, Advanced for troubleshooting sessions |

## Mode Comparison

| Mode | Guest UI visibility | Host resource cost | CLI / remote support | Best for |
| --- | --- | --- | --- | --- |
| Window | Full guest desktop in a window | Baseline memory plus guest RAM | Full, via `prlctl` | Everyday macOS or Linux work with visible VM chrome |
| Coherence | Guest apps only, desktop hidden | Slightly higher integration overhead | Full, `prlctl` reports VM state normally | Mixed workflows where guest and Windows apps sit side by side |
| Full Screen | Immersive, hides Windows shell | Highest GPU and VRAM use | Full, but UI interaction is exclusive | Presentations, media, and OS-specific testing that needs the whole display |
| Headless | None, background execution only | Lowest host UI overhead, guest RAM only | Primary target for `prlctl` and automation | Build agents, lab machines, and scheduled test runs |
| Remote | Console view of a VM on another host | Local UI cost plus network traffic | Uses remote access permissions | Managing VMs hosted on separate Parallels workstations |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Enter full screen for active VM | Ctrl+Alt+F |
| Exit full screen and return to Window mode | Ctrl+Alt+F again |
| Release keyboard and mouse from guest | Ctrl+Alt |
| Switch to Coherence mode | Ctrl+Alt+C |
| Windows Start menu inside the guest | Ctrl+Alt+S |
| Copy from guest to host clipboard | Guest copy, then Ctrl+V on host |
| Paste from host to guest clipboard | Ctrl+C on host, then guest paste |
| Take a VM snapshot | Ctrl+Alt+N |
| Suspend the active VM | Ctrl+Alt+Q |
| Open Parallels Desktop Control Center | Ctrl+Alt+P |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `prlctl start` | `<vm_id>` | Boots a stopped VM, including headless guests |
| `prlctl stop` | `<vm_id> [--kill]` | Gracefully shuts down a guest, or forces off with `--kill` |
| `prlctl create` | `<vm_name> --distribution <os>` | Creates a new VM from a named configuration template |
| `prlctl list` | `[--all] [-o name,status,ip_configured]` | Lists VMs and selected output fields for scripting |
| `prlctl snapshot` | `<vm_id> --name <label>` | Captures a named snapshot for later rollback |
| `prlctl exec` | `<vm_id> <command>` | Runs a command inside a running guest that has Parallels Tools |
| `prlctl ip_configured` | `<vm_id>` | Prints the guest's assigned IP address for automation |
| `prlctl set` | `<vm_id> --device-set ...` | Changes CPU, memory, or device assignment on a VM |

```bash
prlctl list --all -o name,status,ip_configured && prlctl exec "WinTest" cmd.exe /c "echo ready"
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Command completed successfully |
| 1 | Generic failure, often a stopped VM or bad argument |
| 2 | Invalid flag or missing required argument |
| 3 | Authentication or license rejection |
| 4 | VM busy, locked by another process or session |

## Troubleshooting

### Shared clipboard stops syncing between host and guest

Text and images stop crossing the host/guest boundary after a guest update or resume from pause.

1. Confirm Parallels Tools is installed and up to date inside the guest.
2. Disable Shared Clipboard in the VM configuration, apply, then re-enable it.
3. Restart the guest's Parallels Tools service from the guest operating system.
4. Shut down the VM fully, restart the Parallels Desktop host service, and boot the VM again.

### Guest has no network after a Windows update or host sleep

The VM boots but receives no IP address or cannot reach the network while the Windows host is online.

1. Open the VM configuration, Hardware, Network, and switch the adapter from Shared to Bridged, verify connectivity, then switch back.
2. Restart the `Parallels Desktop` host service from `services.msc`.
3. Re-run the Parallels network driver installer from the Parallels Desktop installation folder.
4. Disable and re-enable the host's physical network adapter, then reboot the guest.

### Coherence mode shows black windows or ghost app frames

Guest applications open in Coherence but render as black rectangles or leave stale window borders.

1. Switch the VM out of Coherence to Window mode using Ctrl+Alt+C.
2. Update Parallels Tools in the guest to the version bundled with the current host build.
3. Set the VM's GPU to Software rendering in configuration, then re-enable hardware acceleration.
4. Restart the guest's window manager or desktop session and return to Coherence.

### Remote VM connection fails with a permission error

Connecting to a VM on another Parallels host returns an access denied or handshake failure.

1. Verify the remote host is running and its Parallels Desktop service is reachable on the network.
2. Confirm your account is granted remote access permissions on the target host.
3. Check that Windows Defender Firewall allows the Parallels remote access ports on both machines.
4. Re-enter credentials in the Remote VM dialog and retry after a host service restart.

## FAQ

### Can I run a macOS guest on a Windows host with Parallels Desktop 19 Pro?

macOS guests are only permitted on hosts that satisfy vendor licensing, which in practice is Apple hardware. On a Windows host, Parallels Desktop 19 Pro is used for Linux and Windows guests; macOS guests require an Apple-managed host and current license entitlement.

### Does Coherence mode require Parallels Tools inside every guest?

Yes. Shared applications, clipboard sync, drag and drop, and Coherence window behavior all depend on Parallels Tools being installed and current in the guest. VMs without the tools run only in Window or Full Screen modes.

### How do I find a VM's IP address for scripting without opening the UI?

Use `prlctl ip_configured <vm_id>` from a command prompt, or `prlctl list -o name,ip_configured --all` to dump every VM at once. The guest must be running with Parallels Tools for the address to be reported.

## Notes

Parallels, Parallels Desktop, and the Parallels logo are trademarks of Parallels International GmbH. Windows and Hyper-V are trademarks of Microsoft Corporation. macOS is a trademark of Apple Inc. Linux is a trademark of Linus Torvalds. Product behavior and system requirements vary by build and edition.