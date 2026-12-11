# Bench Results Index

Generated from the runs under `results/`, one directory per run at `<bench>/<cell>/<machine class>/<run>/`, and regenerated from them on every run. Each run holds its samples, meta, report and summary.

## registry-cold/registry-cold_n100

### linux-x86_64-c4-container-intel, 6 run(s)

Latest: `20261209T003825Z-bcdb739`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 533.41 us | 29.94x |
| cold_part_close | 17.81 us | 1.00x |
| cold_part_config | 332.88 us | 18.69x |
| cold_part_gather | 282.94 us | 15.88x |
| cold_part_parse | 237.96 us | 13.36x |
| cold_part_read | 53.09 us | 2.98x |
| cold_part_view | 93.28 us | 5.24x |
| index_cold | 14.10 ms | 791.60x |
| index_part_sources | 7.77 ms | 436.36x |
| index_warm_open | 9.98 ms | 560.27x |
| lint_open_bare | 69.72 us | 3.91x |
| lint_open_index | 166.81 us | 9.36x |
| registry_check | 1.68 ms | 94.39x |
| registry_index_warm | 10.01 ms | 562.09x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)

## registry-cold/registry-cold_n1000

### linux-x86_64-c4-container-intel, 6 run(s)

Latest: `20261211T135338Z-28f5016a`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 3.05 ms | 34.18x |
| cold_part_close | 259.53 us | 2.91x |
| cold_part_config | 293.84 us | 3.29x |
| cold_part_gather | 2.67 ms | 29.89x |
| cold_part_parse | 2.41 ms | 27.06x |
| cold_part_read | 89.21 us | 1.00x |
| cold_part_view | 971.19 us | 10.89x |
| index_cold | 10.50 ms | 117.66x |
| index_open | 532.91 us | 5.97x |
| index_warm_churned | 8.27 ms | 92.68x |
| index_warm_open | 7.07 ms | 79.29x |
| index_warm_rollover | 7.95 ms | 89.14x |
| ref_check | 123.77 ms | 1387.33x |
| ref_index_warm | 51.00 ms | 571.65x |
| registry_check | 10.43 ms | 116.95x |
| registry_index_warm | 7.43 ms | 83.31x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)

## registry-cold/registry-cold_n10000

### linux-x86_64-c4-container-intel, 6 run(s)

Latest: `20261209T003825Z-bcdb739`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 43.51 ms | 515.86x |
| cold_part_close | 5.36 ms | 63.58x |
| cold_part_config | 309.73 us | 3.67x |
| cold_part_gather | 37.93 ms | 449.65x |
| cold_part_parse | 28.73 ms | 340.54x |
| cold_part_read | 1.03 ms | 12.20x |
| cold_part_view | 11.41 ms | 135.26x |
| index_cold | 323.33 ms | 3833.12x |
| index_part_sources | 13.73 ms | 162.80x |
| index_warm_open | 284.14 ms | 3368.48x |
| lint_open_bare | 84.35 us | 1.00x |
| lint_open_index | 5.27 ms | 62.45x |
| registry_check | 130.31 ms | 1544.84x |
| registry_index_warm | 296.55 ms | 3515.65x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)

## registry-cold/registry-cold_n3000

### linux-x86_64-c4-container-intel, 6 run(s)

Latest: `20261209T003825Z-bcdb739`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 10.06 ms | 128.91x |
| cold_part_close | 1.22 ms | 15.63x |
| cold_part_config | 808.46 us | 10.36x |
| cold_part_gather | 9.39 ms | 120.42x |
| cold_part_parse | 8.64 ms | 110.74x |
| cold_part_read | 446.88 us | 5.73x |
| cold_part_view | 2.93 ms | 37.57x |
| index_cold | 92.30 ms | 1183.34x |
| index_part_sources | 8.73 ms | 111.92x |
| index_warm_open | 83.91 ms | 1075.75x |
| lint_open_bare | 78.00 us | 1.00x |
| lint_open_index | 3.80 ms | 48.74x |
| registry_check | 34.91 ms | 447.59x |
| registry_index_warm | 82.93 ms | 1063.13x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)

## registry-cold/registry-cold_n30000

### linux-x86_64-c4-container-intel, 3 run(s)

Latest: `20261209T003825Z-bcdb739`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 154.27 ms | 1188.57x |
| cold_part_close | 15.21 ms | 117.18x |
| cold_part_config | 378.41 us | 2.92x |
| cold_part_gather | 128.81 ms | 992.42x |
| cold_part_parse | 99.09 ms | 763.45x |
| cold_part_read | 4.07 ms | 31.35x |
| cold_part_view | 58.75 ms | 452.68x |
| index_cold | 1197.11 ms | 9223.40x |
| index_part_sources | 41.54 ms | 320.05x |
| index_warm_open | 983.38 ms | 7576.67x |
| lint_open_bare | 129.79 us | 1.00x |
| lint_open_index | 17.95 ms | 138.33x |
| registry_check | 501.72 ms | 3865.62x |
| registry_index_warm | 1290.07 ms | 9939.66x |

- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)

## registry-index-form/registry-index-form_n100

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261211T095357Z-fa65ab0c`

| variant | median | vs best |
|---|---|---|
| decode_json | 72.22 us | 22.36x |
| decode_postcard | 43.23 us | 13.38x |
| decode_toml | 1.09 ms | 339.00x |
| key_git_blob | 43.33 us | 13.41x |
| key_sha256 | 6.40 us | 1.98x |
| key_stat | 3.23 us | 1.00x |
| key_tree | 1.87 ms | 578.94x |
| parse | 207.38 us | 64.20x |
| read | 25.85 us | 8.00x |

- [20261211T095357Z-fa65ab0c](registry-index-form/registry-index-form_n100/linux-x86_64-c4-container-intel/20261211T095357Z-fa65ab0c/report.md)

## registry-index-form/registry-index-form_n1000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261211T095357Z-fa65ab0c`

| variant | median | vs best |
|---|---|---|
| decode_json | 1.02 ms | 53.58x |
| decode_postcard | 551.07 us | 29.08x |
| decode_toml | 10.93 ms | 576.80x |
| key_git_blob | 262.17 us | 13.83x |
| key_sha256 | 68.70 us | 3.63x |
| key_stat | 18.95 us | 1.00x |
| key_tree | 1.87 ms | 98.58x |
| parse | 2.49 ms | 131.44x |
| read | 139.74 us | 7.37x |

- [20261211T095357Z-fa65ab0c](registry-index-form/registry-index-form_n1000/linux-x86_64-c4-container-intel/20261211T095357Z-fa65ab0c/report.md)

## registry-index-form/registry-index-form_n10000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261211T095357Z-fa65ab0c`

| variant | median | vs best |
|---|---|---|
| decode_json | 10.05 ms | 55.71x |
| decode_postcard | 6.13 ms | 34.00x |
| decode_toml | 100.68 ms | 558.32x |
| key_git_blob | 2.53 ms | 14.05x |
| key_sha256 | 881.59 us | 4.89x |
| key_stat | 180.32 us | 1.00x |
| key_tree | 2.17 ms | 12.02x |
| parse | 25.81 ms | 143.11x |
| read | 1.42 ms | 7.88x |

- [20261211T095357Z-fa65ab0c](registry-index-form/registry-index-form_n10000/linux-x86_64-c4-container-intel/20261211T095357Z-fa65ab0c/report.md)

## registry-index-form/registry-index-form_n3000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261211T095357Z-fa65ab0c`

| variant | median | vs best |
|---|---|---|
| decode_json | 3.04 ms | 68.45x |
| decode_postcard | 1.74 ms | 39.32x |
| decode_toml | 30.86 ms | 695.60x |
| key_git_blob | 771.42 us | 17.39x |
| key_sha256 | 221.24 us | 4.99x |
| key_stat | 44.36 us | 1.00x |
| key_tree | 1.75 ms | 39.55x |
| parse | 7.71 ms | 173.80x |
| read | 426.24 us | 9.61x |

- [20261211T095357Z-fa65ab0c](registry-index-form/registry-index-form_n3000/linux-x86_64-c4-container-intel/20261211T095357Z-fa65ab0c/report.md)

## registry-index-form/registry-index-form_n30000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261211T095357Z-fa65ab0c`

| variant | median | vs best |
|---|---|---|
| decode_json | 34.15 ms | 53.27x |
| decode_postcard | 24.78 ms | 38.66x |
| decode_toml | 326.09 ms | 508.65x |
| key_git_blob | 8.27 ms | 12.90x |
| key_sha256 | 2.82 ms | 4.40x |
| key_stat | 641.09 us | 1.00x |
| key_tree | 2.22 ms | 3.46x |
| parse | 80.19 ms | 125.08x |
| read | 5.02 ms | 7.83x |

- [20261211T095357Z-fa65ab0c](registry-index-form/registry-index-form_n30000/linux-x86_64-c4-container-intel/20261211T095357Z-fa65ab0c/report.md)

## registry-load/registry-load_n100

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261205T042808Z-de3c32a-dirty`

| variant | median | vs best |
|---|---|---|
| table_all | 1.04 ms | 4.58x |
| table_one | 589.59 us | 2.59x |
| today_all | 565.49 us | 2.49x |
| today_one | 227.54 us | 1.00x |

- [20261205T042808Z-de3c32a-dirty](registry-load/registry-load_n100/linux-x86_64-c4-container-intel/20261205T042808Z-de3c32a-dirty/report.md)

## registry-load/registry-load_n1000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261205T042808Z-de3c32a-dirty`

| variant | median | vs best |
|---|---|---|
| table_all | 5.52 ms | 3.18x |
| table_one | 2.84 ms | 1.64x |
| today_all | 7.32 ms | 4.21x |
| today_one | 1.74 ms | 1.00x |

- [20261205T042808Z-de3c32a-dirty](registry-load/registry-load_n1000/linux-x86_64-c4-container-intel/20261205T042808Z-de3c32a-dirty/report.md)

## registry-load/registry-load_n10000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261205T042808Z-de3c32a-dirty`

| variant | median | vs best |
|---|---|---|
| table_all | 62.63 ms | 3.23x |
| table_one | 19.95 ms | 1.03x |
| today_all | 57.11 ms | 2.95x |
| today_one | 19.39 ms | 1.00x |

- [20261205T042808Z-de3c32a-dirty](registry-load/registry-load_n10000/linux-x86_64-c4-container-intel/20261205T042808Z-de3c32a-dirty/report.md)

## registry-load/registry-load_n3000

### linux-x86_64-c4-container-intel, 1 run(s)

Latest: `20261205T042808Z-de3c32a-dirty`

| variant | median | vs best |
|---|---|---|
| table_all | 16.97 ms | 7.73x |
| table_one | 2.87 ms | 1.31x |
| today_all | 16.66 ms | 7.58x |
| today_one | 2.20 ms | 1.00x |

- [20261205T042808Z-de3c32a-dirty](registry-load/registry-load_n3000/linux-x86_64-c4-container-intel/20261205T042808Z-de3c32a-dirty/report.md)
