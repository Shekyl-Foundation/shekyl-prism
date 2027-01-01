| Mode | Set | Processes | Bytes marked | Processes with an error, by class |
| --- | --- | ---: | --- | --- |
| `baseline` | `p248` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p324` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p376` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p500` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p664` | 1 | 0 | harness 1, startup 1 |
| `prim` | `p248` | 260 | 129 | harness 260, startup 260 |
| `prim` | `p324` | 260 | 193 | harness 260, startup 260 |
| `prim` | `p376` | 260 | 193 | harness 260, startup 260 |
| `prim` | `p500` | 260 | 257 | harness 260, startup 260 |
| `prim` | `p664` | 260 | 353 | harness 260, startup 260 |
| `control-branch` | `p248` | 1 | 32 | control 1 |
| `control-branch` | `p324` | 1 | 32 | control 1 |
| `control-branch` | `p376` | 1 | 32 | control 1 |
| `control-branch` | `p500` | 1 | 32 | control 1 |
| `control-branch` | `p664` | 1 | 32 | control 1 |
| `control-index` | `p248` | 1 | 32 | control 1 |
| `control-index` | `p324` | 1 | 32 | control 1 |
| `control-index` | `p376` | 1 | 32 | control 1 |
| `control-index` | `p500` | 1 | 32 | control 1 |
| `control-index` | `p664` | 1 | 32 | control 1 |
| `fixed-off` | `p248` | 352 | 1096, 1240 | exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p324` | 352 | 1544, 1688 | exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p376` | 353 | 1544, 1688 | exit-verdict 353, harness 353, startup 353 |
| `fixed-off` | `p500` | 352 | 1992, 2136 | exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p664` | 352 | 2664, 2808 | exit-verdict 352, harness 352, startup 352 |

| Mode | Class | Kind | Site | Processes, by set |
| --- | --- | --- | --- | --- |
| `baseline` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-branch` | control | UninitCondition | `__strcspn_sse42 :` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-branch` | control | UninitCondition | `__strlen_avx2 : < init mod.rs:41` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-branch` | control | UninitCondition | `_int_realloc : < init mod.rs:41` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-branch` | control | UninitCondition | `control_branch ct_probe.rs:187 < run ct_probe.rs:321` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-branch` | control | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-index` | control | UninitCondition | `__strcspn_sse42 :` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-index` | control | UninitCondition | `__strlen_avx2 : < init mod.rs:41` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-index` | control | UninitCondition | `_int_realloc : < init mod.rs:41` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-index` | control | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `control-index` | control | UninitValue | `control_index ct_probe.rs:205 < run ct_probe.rs:323` | `p248` 1, `p324` 1, `p376` 1, `p500` 1, `p664` 1 |
| `fixed-off` | exit-verdict | UninitCondition | `verdict_of mod.rs:388 < exit_verdict mod.rs:411` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-off` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `prim` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 260, `p324` 260, `p376` 260, `p500` 260, `p664` 260 |

| Kind | Site of the `variable` mode | Processes, by set |
| --- | --- | --- |
