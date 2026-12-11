# Bench Results Index

Generated from the runs under `results/`, one directory per run at `<bench>/<cell>/<machine class>/<run>/`, and regenerated from them on every run. Each run holds its samples, meta, report and summary.

## registry-cold/registry-cold_n100

### linux-x86_64-c4-container-intel, 8 run(s)

Latest: `20261211T205818Z-4b810c27`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 432.94 us | 29.60x |
| cold_part_close | 14.63 us | 1.00x |
| cold_part_config | 262.93 us | 17.98x |
| cold_part_gather | 234.16 us | 16.01x |
| cold_part_parse | 218.30 us | 14.93x |
| cold_part_read | 27.87 us | 1.91x |
| cold_part_view | 78.51 us | 5.37x |
| index_cold | 1.46 ms | 100.12x |
| index_open | 83.51 us | 5.71x |
| index_part_sources | 22.26 us | 1.52x |
| index_warm_churned | 1.27 ms | 87.02x |
| index_warm_open | 1.12 ms | 76.78x |
| index_warm_rollover | 1.46 ms | 100.04x |
| lint_open_bare | 47.64 us | 3.26x |
| ref_check | 49.46 ms | 3381.78x |
| ref_index_warm | 39.49 ms | 2700.03x |
| registry_check | 1.32 ms | 90.55x |
| registry_index_warm | 1.21 ms | 82.67x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)
- [20261211T205818Z-4b810c27](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T205818Z-4b810c27/report.md)

## registry-cold/registry-cold_n1000

### linux-x86_64-c4-container-intel, 8 run(s)

Latest: `20261211T205818Z-4b810c27`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 2.95 ms | 70.43x |
| cold_part_close | 219.55 us | 5.25x |
| cold_part_config | 263.84 us | 6.31x |
| cold_part_gather | 2.59 ms | 61.82x |
| cold_part_parse | 2.41 ms | 57.66x |
| cold_part_read | 78.57 us | 1.88x |
| cold_part_view | 714.97 us | 17.09x |
| index_cold | 9.35 ms | 223.64x |
| index_open | 604.12 us | 14.44x |
| index_part_sources | 41.83 us | 1.00x |
| index_warm_churned | 7.89 ms | 188.62x |
| index_warm_open | 6.81 ms | 162.89x |
| index_warm_rollover | 7.44 ms | 177.78x |
| lint_open_bare | 50.77 us | 1.21x |
| ref_check | 124.04 ms | 2965.38x |
| ref_index_warm | 45.43 ms | 1086.11x |
| registry_check | 8.97 ms | 214.42x |
| registry_index_warm | 7.86 ms | 187.85x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)
- [20261211T205818Z-4b810c27](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T205818Z-4b810c27/report.md)

## registry-cold/registry-cold_n10000

### linux-x86_64-c4-container-intel, 8 run(s)

Latest: `20261211T205818Z-4b810c27`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 35.67 ms | 732.92x |
| cold_part_close | 3.51 ms | 72.20x |
| cold_part_config | 339.60 us | 6.98x |
| cold_part_gather | 31.85 ms | 654.43x |
| cold_part_parse | 25.04 ms | 514.50x |
| cold_part_read | 836.76 us | 17.20x |
| cold_part_view | 11.45 ms | 235.29x |
| index_cold | 128.49 ms | 2640.35x |
| index_open | 1.93 ms | 39.73x |
| index_part_sources | 262.18 us | 5.39x |
| index_warm_churned | 100.82 ms | 2071.81x |
| index_warm_open | 92.04 ms | 1891.45x |
| index_warm_rollover | 105.73 ms | 2172.70x |
| lint_open_bare | 48.66 us | 1.00x |
| ref_check | 897.65 ms | 18446.15x |
| ref_index_warm | 141.18 ms | 2901.23x |
| registry_check | 117.77 ms | 2420.10x |
| registry_index_warm | 105.09 ms | 2159.56x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)
- [20261211T205818Z-4b810c27](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T205818Z-4b810c27/report.md)

## registry-cold/registry-cold_n3000

### linux-x86_64-c4-container-intel, 8 run(s)

Latest: `20261211T205818Z-4b810c27`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 10.15 ms | 70.07x |
| cold_part_close | 1.21 ms | 8.37x |
| cold_part_config | 672.03 us | 4.64x |
| cold_part_gather | 8.06 ms | 55.63x |
| cold_part_parse | 7.70 ms | 53.16x |
| cold_part_read | 273.45 us | 1.89x |
| cold_part_view | 3.17 ms | 21.85x |
| index_cold | 36.92 ms | 254.84x |
| index_open | 2.37 ms | 16.39x |
| index_part_sources | 144.86 us | 1.00x |
| index_warm_churned | 26.11 ms | 180.23x |
| index_warm_open | 25.36 ms | 175.07x |
| index_warm_rollover | 28.68 ms | 198.02x |
| lint_open_bare | 345.42 us | 2.38x |
| ref_check | 447.98 ms | 3092.57x |
| ref_index_warm | 257.12 ms | 1774.97x |
| registry_check | 31.90 ms | 220.21x |
| registry_index_warm | 23.91 ms | 165.07x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)
- [20261211T205818Z-4b810c27](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T205818Z-4b810c27/report.md)

## registry-cold/registry-cold_n30000

### linux-x86_64-c4-container-intel, 5 run(s)

Latest: `20261211T205818Z-4b810c27`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 121.40 ms | 735.86x |
| cold_part_close | 16.12 ms | 97.72x |
| cold_part_config | 285.16 us | 1.73x |
| cold_part_gather | 99.75 ms | 604.64x |
| cold_part_parse | 77.88 ms | 472.06x |
| cold_part_read | 2.70 ms | 16.40x |
| cold_part_view | 47.16 ms | 285.88x |
| index_cold | 428.46 ms | 2597.21x |
| index_open | 6.60 ms | 40.01x |
| index_part_sources | 763.67 us | 4.63x |
| index_warm_churned | 356.94 ms | 2163.63x |
| index_warm_open | 329.85 ms | 1999.44x |
| index_warm_rollover | 351.42 ms | 2130.20x |
| lint_open_bare | 164.97 us | 1.00x |
| ref_check | 2515.04 ms | 15245.34x |
| ref_index_warm | 394.77 ms | 2392.99x |
| registry_check | 399.67 ms | 2422.68x |
| registry_index_warm | 319.19 ms | 1934.83x |

- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)
- [20261211T205818Z-4b810c27](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T205818Z-4b810c27/report.md)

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
