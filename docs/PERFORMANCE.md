# Performance and verification

One local Windows 10 Home 19045 laptop, Intel Core i7-7500U, four logical processors, about 8 GB RAM. Windows reported Intel HD Graphics 620 and Radeon R5 M330. Hardware runs used the default D3D11 adapter. Its exact identity was not logged. Measurements are single runs, with other desktop processes active. No concurrent game, battery test, full drive, cold disk, Windows 11 machine or 165 Hz monitor was tested.

## File Galaxy Odyssey 0.4.0

Portable hardware build at 1600 × 837, measured before the final keyboard shortcut timing fix. The first two profiles use the demo map with --profile --no-intro during rotation. The third uses --profile --tour and samples seconds 2–10 of the 12-second opening flight. The tour remains in motion at seconds 10–12, so its final counters are unsuitable for an idle comparison. Timings do not measure disk scanning, the default short intro on its own or concurrent gameplay.

| Mode and cap | FPS | Frame median / p95 | Submit median / p95 | CPU | Process 3D GPU | Peak working set |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eco 30 | 29.48 | 33.92 / 34.27 ms | 6.22 / 18.68 ms | 6.32% | 15.61% | 62.8 MiB |
| Normal 60 | 58.06 | 17.02 / 17.94 ms | 4.92 / 15.95 ms | 8.51% | 48.39% | 76.7 MiB |
| Long flight 60 | 58.39 | 16.98 / 17.91 ms | 0.95 / 5.82 ms | 1.08% | 52.03% | 54.5 MiB |

The two rotation profiles each recorded one final draw, unchanged GPU counters and 0.016 CPU seconds between idle samples. Logs for [Eco frames](measurements/galaxy-frames-12440.csv), [Eco usage](measurements/v4-eco-usage.csv), [Normal frames](measurements/galaxy-frames-5776.csv), [Normal usage](measurements/v4-normal-usage.csv), [tour frames](measurements/galaxy-frames-11956.csv) and [tour usage](measurements/v4-tour-usage.csv) are included.

The 17 Windows tests include the three primary flybys, arrival framing, loading a child only when opened, stable IDs on revisits, actual file lengths and the scope of browsing search. The startup map and navigation into Downloads and back were also checked in the native window.

## File Galaxy Orbit 0.3.0

Portable release, 1600 × 837, default hardware renderer. The camera profile below uses the same sampling procedure as 0.2.0. It measures moving the camera on the demo system. It does not time the hover effects or folder transitions in isolation.

| Mode and cap | FPS | Frame median / p95 | Submit median / p95 | CPU | Process 3D GPU | Peak working set |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eco 30 | 29.47 | 33.92 / 34.31 ms | 5.39 / 17.97 ms | 4.07% | 13.22% | 58.5 MiB |
| Normal 60 | 56.78 | 17.02 / 21.52 ms | 5.99 / 21.26 ms | 11.28% | 42.73% | 56.1 MiB |

Both runs recorded one boundary draw. Between the two idle samples at about 11 and 13 seconds, the 3D counters stayed constant and CPU time increased by 0 seconds in Eco and 0.047 seconds in Normal. See the [Eco frames](measurements/galaxy-frames-13180.csv), [Eco counters](measurements/v3-eco-usage.csv), [Normal frames](measurements/galaxy-frames-7276.csv) and [Normal counters](measurements/v3-normal-usage.csv).

The 15 tests passed with the Windows fixtures, including new checks for matching camera poses, reversible interpolation, interruption and reduced motion. The application was inspected in Windows during folder entry and return. The inspection also covered the category effects and different outer trails on two video folders.

## File Galaxy 3D 0.2.0

The table below uses the release build before the hover effects, on the laptop above, 1600 × 837 client area. The explicit --profile run rotates the camera for ten seconds. It samples intervals and CPU submission times from seconds 2–10, then switches off motion for the idle phase. These figures describe interactive movement. The ambient animation uses its own lower redraw rate. Profile settings and methods for timings and Windows counters are described below.

| Mode and cap | FPS | Frame median / p95 | Submit median / p95 | CPU | Process 3D GPU | Peak working set |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eco 30 | 29.46 | 33.91 / 34.36 ms | 4.66 / 10.30 ms | 4.76% | 11.91% | 50.6 MiB |
| Normal 60 | 58.48 | 16.97 / 17.81 ms | 3.68 / 9.78 ms | 6.14% | 39.18% | 53.3 MiB |
| Ultra 165 | 60.07 | 16.65 / 18.09 ms | 16.45 / 17.42 ms | 8.06% | 61.36% | 51.3 MiB |

The final portable build with hover effects repeated the Normal camera test at 1600 × 837. It averaged 57.64 FPS with 17.07 / 18.11 ms median / p95 intervals, 5.93 / 16.65 ms submission, 10.25% CPU, 30.95% 3D engine use and 58.5 MiB peak working set. There was one boundary draw. Process CPU and GPU counters stayed unchanged between seconds 11.86 and 13.89. This run measures camera motion without repeated pointer interactions. See [frame data](measurements/galaxy-frames-13100.csv) and [usage samples](measurements/v2-final-normal-usage.csv).

The 3D scene costs more GPU time than the first release. Use Eco when sharing the GPU with another application. Normal and Ultra had one boundary draw each and no 3D engine counter increase from about seconds 11–13. The second Eco run recorded 23 draws after motion stopped and a counter increase, so that interval cannot demonstrate uninterrupted sleep. The first Eco run had one boundary draw but its first GPU counter collection finished late. The table uses the repeated Eco run with the counter provider warmed up.

Raw frame logs are in measurements/galaxy-frames-3260.csv (Eco), galaxy-frames-14576.csv (Normal) and galaxy-frames-10780.csv (Ultra). The initial Eco run is galaxy-frames-972.csv. Per-mode process samples have the v2- prefix.

All 11 tests passed including two GPU layout and instance-limit tests and the Windows permission and junction fixtures. The 3D release was visually inspected in a native window, including rapid camera dragging, a tilted view, animated bodies and background galaxies, object selection and the final packaged EXE. The previous WARP and disk measurements below belong to version 0.1.0. No new WARP throughput measurement was made.

## Version 0.1.0 reference results

### Metadata and search

The release measurement binary created 1,000 empty files per directory under a private temporary tree, with repeated names and Cyrillic directory names. Scan timing excludes setup and teardown. The filesystem could cache freshly created entries. The standalone harness calls the scanner directly, with no UI rendering. Peak working set includes process startup and fixture creation, measured before search. CPU time comes from GetProcessTimes and has coarse resolution.

| Workload | Elapsed | Process CPU | Peak working set | Search |
| --- | ---: | ---: | ---: | ---: |
| 10,000 files on disk | 23.4 ms | 31 ms | 6.72 MiB | 0.75 ms |
| 100,000 files on disk | 271.6 ms | 281 ms | 16.74 MiB | 5.49 ms |
| 1,000,000 synthetic file entries in RAM | 635.5 ms | 578 ms | 118.39 MiB | 54.42 ms |

The last row measures generating and inserting entries and propagating totals, without filesystem enumeration. The search for FRAME-99 matched 110, 1,100 and 11,000 entries respectively. It included page selection and materializing the first page. Real workloads vary with storage, directory depth, filename length, Unicode, cache state, antivirus and access failures.

Run each command from the project directory. A physical one-million-file fixture is optional and can take substantial time and filesystem space.

```powershell
cargo run --release --locked --bin measure -- 10000
cargo run --release --locked --bin measure -- 100000
cargo run --release --locked --bin measure -- model
```

## Interactive graphics

The release profiler ran the sample galaxy at 1600 × 837 client pixels. It animated camera rotation for ten seconds, excluded the first two seconds from the frame samples and allowed five idle seconds. The rows below cover the rendering milestone before final sidebar, icon and fallback-default changes. Timing includes the egui interface. FPS and interval statistics come from frame-start timestamps. Submission measures CPU wall time through Present, which can include driver waiting. It does not isolate GPU rendering or measure frames actually displayed.

| Mode and cap | FPS | Frame interval median / p95 | Submit median / p95 | CPU | 3D GPU | Peak working set |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eco 30 | 29.5 | 33.91 / 34.42 ms | 4.14 / 7.19 ms | 3.5% | 8.8% | 66.3 MiB |
| Normal 60 | 57.9 | 17.03 / 17.99 ms | 4.56 / 17.11 ms | 8.8% | 17.4% | 60.8 MiB |
| Ultra 165 | 60.1 | 16.64 / 21.02 ms | 16.39 / 19.95 ms | 15.4% | 19.5% | 61.5 MiB |
| WARP Eco 30 | 29.5 | 33.90 / 34.42 ms | 3.92 / 6.00 ms | 71.0% | — | 62.9 MiB |

CPU is the difference in process CPU seconds across roughly seconds 3–8 divided by elapsed time and four logical processors. 3D usage is the change in Windows per-process raw GPU engine RunningTime in 100 ns units divided by elapsed time. Each hardware run exposed one matching 3D engine. WARP exposed five counters, so their sum would not be a comparable physical GPU percentage. WARP was expensive during motion and now defaults to reduced motion.

There was one boundary draw at the transition to idle in each profile. Between about seconds 11 and 13, the hardware 3D counters stayed unchanged. Process CPU increased by 0.016–0.031 seconds in those intervals. A blinking text caret, user input, window exposure or pending updates can wake the app. The 165 FPS setting is a ceiling. This system achieved roughly 60 FPS in Ultra.

Run the EXE with `--profile` plus the desired mode switches in a writable working directory. This explicit diagnostic mode exits after the run and creates a new galaxy-frames-PID.csv containing the configuration line and per-frame seconds and submit_ms. The [recorded samples](measurements/) include frame logs, process counters and scan output. Usage CSV fields are elapsed seconds, CPU seconds, working-set bytes, peak working-set bytes, cumulative 3D counter ticks and matching counter count. Those CSV files use the host's decimal comma.

## Correctness

All 13 tests passed in the 0.2.0 Windows run. Four tests cover GPU instance layout and bounds, chart picking and hover transitions including reduced motion. Nine cover the scanner and queries. They covered missing roots, real directory access denial with a readable sibling, bounded permission-error messages, a junction back to its own root, partial cancellation, Unicode and repeated filenames beyond 260 characters, page location and sorting, post-scan queries and sample aggregation.

The native app was launched and inspected with the sample system and with the project source directory. A live search for measure found a nested file. Selecting it moved the camera and updated the inspector. Go to location showed the correct parent and retained selection. The final portable build was launched again to inspect the largest-first layout. The tests did not launch arbitrary indexed files, force a driver loss, or validate every shell association or display scaling setting.
