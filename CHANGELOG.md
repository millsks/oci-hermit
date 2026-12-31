# Changelog

Each release's downloads are on its [GitHub release page](https://github.com/millsks/oci-hermit/releases).

## 0.3.0 (2026-12-30)

Containers are now real: every command runs in a crun container inside the sandbox, under a monitor process of its
own, so containers can run in the background and be managed like Docker's. The host and guest speak control
protocol 1.8, and `oci-hermit` refuses a guest agent older than 1.4. Replace the whole `oci-hermit` folder; do not
copy the new `oci-hermit` or `hrmt` over an older install. The image store from 0.2.0 keeps working.

### Breaking changes

- Intel Macs (`osx-64`) are no longer supported or released; macOS packages are for Apple silicon only. Apple stops
  shipping macOS for Intel Macs after macOS 26 (#115)

### Features

- Every command runs in a crun container in the sandbox, with Docker's default namespaces, capabilities, masked
  paths and devices (#103, #21)
- Docker's default seccomp profile applies in every container (#108, #102)
- The container state store: `run` records each container, `ps` lists them and `rm` removes them (#101, #20)
- A monitor process per container, as Podman's `conmon`: `run -d` runs a container in the background, `logs [-f]`
  shows its output, and `rm -f` stops and removes it (#104, #22)
- `create`, `start` and `restart`: create a container without starting it, start it in the background or in the
  foreground with `start -a`, and stop and start it again. Every start begins from the image; files that must last
  between runs belong in bind mounts (#116, #77)
- `exec` runs more commands in a running container, with `-i`, `-t`, `-u`, `-e` and `-w` (#106, #22)
- `stop` sends the image's stop signal and kills after `-t`; `kill` sends any signal; Ctrl-C at a foreground `run`
  reaches the container's command (#107, #25)
- `--cpus` and `--memory` limit the container and size its sandbox to fit (#109, #24)
- `wait` prints a container's exit code once it stops (#110, #78)
- `attach` connects this terminal to a running container; Ctrl-P Ctrl-Q leaves it running (#111, #79)
- `container prune` removes stopped containers, and `system df` counts them (#112, #82)
- `cp` copies files between a running container and the host, refusing the same sensitive folders as bind mounts
  (#113, #23)

### Bug fixes

- On Windows, `$(oci-hermit run -d ...)` returns once the container started instead of hanging for as long as it
  runs: the container's monitor no longer keeps the shell's output pipe open (#114, #105)
- Dependencies updated past new advisories in `serde_json` and `url` (#114)

### Documentation

- Releases start as pre-releases; Latest is the one tried on a managed Windows machine (#100)
- The command-line reference covers `create`, `start`, `restart`, `exec`, `stop`, `kill`, `wait`, `attach`, `cp` and
  `container prune`, and the Docker differences page says how containers and restarts differ

## 0.2.0 (2026-11-18)

The host and guest now speak control protocol 1.3, and `oci-hermit` refuses an older guest agent. Replace the whole
`oci-hermit` folder; do not copy the new `oci-hermit` or `hrmt` over a 0.1.0 install. The image store from 0.1.0
keeps working; layer disks are built into it the first time each image runs.

### Features

- `run` runs a pulled or loaded image from its layer disks, stacked with overlayfs under a writable layer that is
  thrown away when the run ends, so an image of any size runs in 512 MiB instead of twice its size in memory. An
  image run straight from a path, or one with more than 20 layers, still goes into memory (#98, #17)
- Each image layer is built once into a read-only EROFS disk and kept in the store; `rmi` and `image prune` remove
  the disks with their layers, and `system df` counts them (#97, #16)
- `manifest inspect` shows an image's platforms and digests without pulling it (#95, #76)
- Per-registry CA certificates and client certificates for `pull`, `login` and `manifest inspect`, from Podman's
  and Docker's `certs.d` folders or `--cert-dir`, without admin rights; `machine info` lists the folders it reads
  (#94, #86)

### Bug fixes

- The release's source archive falls back to verified mirrors when a download host fails (#92)
- The Windows CI package step no longer fails with "Permission denied" (#96)

### Documentation

- Getting started shows how to check the Windows download and what to do when a browser download never finishes
  (#92)
- The private registry field manual covers registries with their own CA or client certificates (#94)

### Refactoring

- `pull` uses oci-hermit's own registry client on reqwest instead of oci-client, which drops the unmaintained
  `chrono` dependency and its advisory exception (#93, #91)

## 0.1.0 (2026-11-17)

The first pre-release.

### Features

- Releases: one download per host with `oci-hermit`, the `hrmt` alias, QEMU and both guests, their licenses, and a
  separate archive with the source of every GPL and LGPL component (#89)
- `login` and `logout`, checked with the registry and stored in Podman's `auth.json` (#88)
- Image commands: `images` (`image ls`), `rmi` (`image rm`), `inspect`, `tag`, `save`, `image prune`,
  `image history`, `image exists`, `system df` and `info` (#85)
- `machine info` shows the guest, the defaults `run` uses, the image store and the registry auth files it reads
  (#74)
- `run` runs an image built for the other architecture when the image has no variant for the host's, with a warning
  (#72)
- `load -i` reads `docker save` archives (old and Docker 25+) and OCI layouts, offline (#71)
- `pull` pulls images from registries, with Podman and Docker logins, and verifies every digest (#70)
- `run` runs the command as the image's `User`, and `-u`/`--user` picks another (#68)
- `run` reports how long each phase took with `OCI_HERMIT_TIMINGS=1` (#64)
- `run` runs a command from a local OCI image, with `-i` and `-t` (#58)
- The control channel between the host tool and the guest agent (#57)
- `machine boot` launches and supervises one sandbox VM (#55)
- A minimal Linux 6.18 LTS guest kernel for x86-64 and arm64 (#52)
- The guest agent runs as PID 1, with early mounts, console logging and a clean power-off (#51)
- A minimal TCG-only QEMU bundle, and a host tool that refuses any other QEMU (#47)

### Bug fixes

- `run` refuses the flags that are not implemented yet instead of ignoring them (#67)
- The x86_64 agent boots under `microvm` (#56)
- The QEMU bundle keeps the option ROM `microvm`'s SeaBIOS needs to boot a kernel (#53)

### Documentation

- A documentation site (#43)
- Getting started on Windows, macOS and Linux (#73)
- When to use oci-hermit (#62)

### Performance

- The QEMU bundle is built without debug info (#49)
