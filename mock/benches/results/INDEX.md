# Bench Results Index

Generated from the runs under `results/`, one directory per run at `<bench>/<cell>/<machine class>/<run>/`, and regenerated from them on every run. Each run holds its samples, meta, report and summary.

## registry-cold/registry-cold_n100

### linux-x86_64-c4-container-intel, 7 run(s)

Latest: `20261211T200754Z-6b3b3c6d`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 448.12 us | 21.11x |
| cold_part_close | 21.23 us | 1.00x |
| cold_part_config | 350.66 us | 16.51x |
| cold_part_gather | 239.87 us | 11.30x |
| cold_part_parse | 214.12 us | 10.08x |
| cold_part_read | 40.73 us | 1.92x |
| cold_part_view | 79.79 us | 3.76x |
| index_cold | 1.62 ms | 76.19x |
| index_open | 76.92 us | 3.62x |
| index_part_sources | 23.80 us | 1.12x |
| index_warm_churned | 1.32 ms | 62.02x |
| index_warm_open | 1.13 ms | 53.00x |
| index_warm_rollover | 1.34 ms | 63.10x |
| lint_open_bare | 142.90 us | 6.73x |
| ref_check | 61.44 ms | 2893.59x |
| ref_index_warm | 42.78 ms | 2014.81x |
| registry_check | 1.71 ms | 80.74x |
| registry_index_warm | 1.34 ms | 63.33x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)

## registry-cold/registry-cold_n1000

### linux-x86_64-c4-container-intel, 7 run(s)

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
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)

## registry-cold/registry-cold_n10000

### linux-x86_64-c4-container-intel, 7 run(s)

Latest: `20261211T200754Z-6b3b3c6d`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 41.16 ms | 831.40x |
| cold_part_close | 4.60 ms | 92.88x |
| cold_part_config | 389.61 us | 7.87x |
| cold_part_gather | 31.26 ms | 631.58x |
| cold_part_parse | 26.27 ms | 530.63x |
| cold_part_read | 1.03 ms | 20.87x |
| cold_part_view | 16.85 ms | 340.36x |
| index_cold | 137.05 ms | 2768.66x |
| index_open | 2.05 ms | 41.39x |
| index_part_sources | 266.97 us | 5.39x |
| index_warm_churned | 116.17 ms | 2346.82x |
| index_warm_open | 128.30 ms | 2591.81x |
| index_warm_rollover | 104.07 ms | 2102.30x |
| lint_open_bare | 49.50 us | 1.00x |
| ref_check | 893.00 ms | 18039.57x |
| ref_index_warm | 151.55 ms | 3061.58x |
| registry_check | 124.96 ms | 2524.29x |
| registry_index_warm | 94.53 ms | 1909.65x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)

## registry-cold/registry-cold_n3000

### linux-x86_64-c4-container-intel, 7 run(s)

Latest: `20261211T200754Z-6b3b3c6d`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 10.39 ms | 91.66x |
| cold_part_close | 1.36 ms | 12.01x |
| cold_part_config | 676.09 us | 5.96x |
| cold_part_gather | 7.83 ms | 69.04x |
| cold_part_parse | 8.04 ms | 70.89x |
| cold_part_read | 311.51 us | 2.75x |
| cold_part_view | 3.74 ms | 33.00x |
| index_cold | 35.59 ms | 313.93x |
| index_open | 2.77 ms | 24.41x |
| index_part_sources | 222.48 us | 1.96x |
| index_warm_churned | 31.94 ms | 281.72x |
| index_warm_open | 41.18 ms | 363.20x |
| index_warm_rollover | 30.21 ms | 266.43x |
| lint_open_bare | 113.38 us | 1.00x |
| ref_check | 542.54 ms | 4785.37x |
| ref_index_warm | 270.76 ms | 2388.12x |
| registry_check | 40.09 ms | 353.56x |
| registry_index_warm | 30.73 ms | 271.05x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)
- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)

## registry-cold/registry-cold_n30000

### linux-x86_64-c4-container-intel, 4 run(s)

Latest: `20261211T200754Z-6b3b3c6d`

| variant | median | vs best |
|---|---|---|
| cold_part_check | 134.23 ms | 2057.07x |
| cold_part_close | 12.68 ms | 194.30x |
| cold_part_config | 270.87 us | 4.15x |
| cold_part_gather | 106.01 ms | 1624.64x |
| cold_part_parse | 79.21 ms | 1213.95x |
| cold_part_read | 3.01 ms | 46.07x |
| cold_part_view | 58.25 ms | 892.69x |
| index_cold | 462.63 ms | 7089.86x |
| index_open | 6.42 ms | 98.43x |
| index_part_sources | 1.06 ms | 16.18x |
| index_warm_churned | 321.56 ms | 4927.94x |
| index_warm_open | 318.43 ms | 4879.96x |
| index_warm_rollover | 357.57 ms | 5479.78x |
| lint_open_bare | 65.25 us | 1.00x |
| ref_check | 2618.35 ms | 40126.79x |
| ref_index_warm | 394.48 ms | 6045.50x |
| registry_check | 461.97 ms | 7079.74x |
| registry_index_warm | 374.21 ms | 5734.77x |

- [20261209T003825Z-bcdb739](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261209T003825Z-bcdb739/report.md)
- [20261211T135338Z-28f5016a](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T135338Z-28f5016a/report.md)
- [20261211T191243Z-1a6695ba](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T191243Z-1a6695ba/report.md)
- [20261211T200754Z-6b3b3c6d](registry-cold/registry-cold_n30000/linux-x86_64-c4-container-intel/20261211T200754Z-6b3b3c6d/report.md)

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
