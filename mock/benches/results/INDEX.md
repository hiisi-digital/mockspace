# Bench Results Index

Generated from the runs under `results/`, one directory per run at `<bench>/<cell>/<machine class>/<run>/`, and regenerated from them on every run. Each run holds its samples, meta, report and summary.

## registry-cold/registry-cold_n100

### linux-x86_64-c4-container-intel, 3 run(s)

Latest: `20261206T093205Z-a13030d`

| variant | median | vs best |
|---|---|---|
| registry_check | 1.41 ms | 1.00x |
| registry_index_warm | 15.71 ms | 11.15x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n100/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)

## registry-cold/registry-cold_n1000

### linux-x86_64-c4-container-intel, 3 run(s)

Latest: `20261206T093205Z-a13030d`

| variant | median | vs best |
|---|---|---|
| registry_check | 10.24 ms | 1.00x |
| registry_index_warm | 37.88 ms | 3.70x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n1000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)

## registry-cold/registry-cold_n10000

### linux-x86_64-c4-container-intel, 3 run(s)

Latest: `20261206T093205Z-a13030d`

| variant | median | vs best |
|---|---|---|
| registry_check | 124.80 ms | 1.00x |
| registry_index_warm | 279.24 ms | 2.24x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n10000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)

## registry-cold/registry-cold_n3000

### linux-x86_64-c4-container-intel, 3 run(s)

Latest: `20261206T093205Z-a13030d`

| variant | median | vs best |
|---|---|---|
| registry_check | 45.40 ms | 1.00x |
| registry_index_warm | 78.33 ms | 1.73x |

- [20261206T075414Z-3313406-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T075414Z-3313406-dirty/report.md)
- [20261206T091638Z-a13030d-dirty](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T091638Z-a13030d-dirty/report.md)
- [20261206T093205Z-a13030d](registry-cold/registry-cold_n3000/linux-x86_64-c4-container-intel/20261206T093205Z-a13030d/report.md)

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
