| Mode | Set | Processes | Bytes marked | Processes with an error, by class |
| --- | --- | ---: | --- | --- |
| `baseline` | `p248` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p324` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p376` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p500` | 1 | 0 | harness 1, startup 1 |
| `baseline` | `p664` | 1 | 0 | harness 1, startup 1 |
| `prim` | `p248` | 260 | 129 | FINDING 40, harness 260, startup 260 |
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
| `fixed-off` | `p248` | 352 | 1096, 1240 | FINDING 352, exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p324` | 352 | 1544, 1688 | exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p376` | 353 | 1544, 1688 | exit-verdict 353, harness 353, startup 353 |
| `fixed-off` | `p500` | 352 | 1992, 2136 | exit-verdict 352, harness 352, startup 352 |
| `fixed-off` | `p664` | 352 | 2664, 2808 | exit-verdict 352, harness 352, startup 352 |
| `fixed-variable` | `p248` | 352 | 1096, 1240 | FINDING 352, exit-row8 352, harness 352, startup 352 |
| `fixed-variable` | `p324` | 352 | 1544, 1688 | exit-row8 352, harness 352, startup 352 |
| `fixed-variable` | `p376` | 353 | 1544, 1688 | exit-row8 353, harness 353, startup 353 |
| `fixed-variable` | `p500` | 352 | 1992, 2136 | exit-row8 352, harness 352, startup 352 |
| `fixed-variable` | `p664` | 352 | 2664, 2808 | exit-row8 352, harness 352, startup 352 |
| `variable` | `p248` | 352 | 992, 1456 | variable 352 |
| `variable` | `p324` | 352 | 1458, 2074 | variable 352 |
| `variable` | `p376` | 353 | 1472, 2192 | variable 353 |
| `variable` | `p500` | 352 | 1952, 2920 | variable 352 |
| `variable` | `p664` | 352 | 2664, 3960 | variable 352 |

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
| `fixed-off` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < div field.rs:291 < sqrt field.rs:358` | `p248` 352 |
| `fixed-off` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < invert field.rs:295 < invert field.rs:352` | `p248` 352 |
| `fixed-off` | exit-verdict | UninitCondition | `verdict_of mod.rs:388 < exit_verdict mod.rs:411` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-off` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < div field.rs:291 < sqrt field.rs:358` | `p248` 352 |
| `fixed-variable` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < invert field.rs:295 < invert field.rs:352` | `p248` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | ` src/basis.rs:155 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `ControlFlow> range.rs:1333 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 188, `p324` 173, `p376` 171, `p500` 181, `p664` 164 |
| `fixed-variable` | exit-row8 | UninitCondition | `UnknownInlinedFun src/identity.rs:46 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `UnknownInlinedFun src/identity.rs:51 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `basis_e src/relation.rs:288 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `ext_decode lib.rs:871 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `multiple_index src/basis.rs:199 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 164, `p324` 179, `p376` 182, `p500` 171, `p664` 188 |
| `fixed-variable` | exit-row8 | UninitCondition | `order_e src/relation.rs:295 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `set_div src/fp_gen.rs:1077 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `span_e src/relation.rs:302 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `sqrt lib.rs:802 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `then_some bool.rs:37 < UnknownInlinedFun walk.rs:262 <  mod.rs:423` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | exit-row8 | UninitCondition | `verdict_of mod.rs:388 <  mod.rs:422` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `fixed-variable` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| `prim-sqrt` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < div field.rs:291 < sqrt field.rs:358` | `p248` 20 |
| `prim-invert` | FINDING | UninitCondition | `set_div src/fp_gen.rs:1077 < invert field.rs:295 < invert field.rs:352` | `p248` 20 |
| `prim` | harness | UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424` | `p248` 260, `p324` 260, `p376` 260, `p500` 260, `p664` 260 |

| Kind | Site of the `variable` mode | Processes, by set |
| --- | --- | --- |
| UninitCondition | ` order.rs:23 < UnknownInlinedFun order.rs:34 < UnknownInlinedFun order.rs:39` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` order.rs:23 < less order.rs:34 < lesser order.rs:39` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` order.rs:23 < less order.rs:34 < row_3_sign walk.rs:490` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` order.rs:49 < row_7_excluded walk.rs:551 < walk walk.rs:671` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` order.rs:49 < row_7_excluded walk.rs:551 < walk walk.rs:714` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` src/basis.rs:155 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` xonly.rs:220 < walk walk.rs:694` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | ` xonly.rs:240 <  xonly.rs:286 <  xonly.rs:298` | `p664` 352 |
| UninitCondition | ` xonly.rs:240 <  xonly.rs:286 <  xonly.rs:300` | `p664` 352 |
| UninitCondition | `ControlFlow> range.rs:1333 <  walk.rs:262 < walk walk.rs:726` | `p248` 188, `p324` 173, `p376` 171, `p500` 181, `p664` 164 |
| UninitValue | `UnknownInlinedFun order.rs:0 < UnknownInlinedFun order.rs:82 < UnknownInlinedFun order.rs:82` | `p248` 352, `p324` 352, `p376` 353, `p500` 352 |
| UninitCondition | `UnknownInlinedFun src/identity.rs:46 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `UnknownInlinedFun src/identity.rs:51 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `UnknownInlinedFun xonly.rs:220 < kernel walk.rs:433 < hop_1 walk.rs:625` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitValue | `__memcpy_avx_unaligned_erms : < UnknownInlinedFun order.rs:0 < UnknownInlinedFun order.rs:82 < UnknownInlinedFun order.rs:82` | `p664` 352 |
| UninitValue | `__memcpy_avx_unaligned_erms : < kernel walk.rs:438 < hop_1 walk.rs:625 < walk walk.rs:664` | `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `__memcpy_avx_unaligned_erms : < kernel walk.rs:438 < hop_1 walk.rs:625 < walk walk.rs:664` | `p664` 352 |
| UninitValue | `__memcpy_avx_unaligned_erms : < row_1_direction walk.rs:0 < hop_1 walk.rs:624 < walk walk.rs:664` | `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `__memcpy_avx_unaligned_erms : < row_1_direction walk.rs:0 < hop_1 walk.rs:624 < walk walk.rs:664` | `p664` 352 |
| UninitCondition | `__strcspn_sse42 :` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `__strlen_avx2 : < init mod.rs:41` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `_int_realloc : < finish_grow mod.rs:556 < grow_amortized mod.rs:528 < grow_one mod.rs:492` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `_int_realloc : < init mod.rs:41` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitValue | `add lib.rs:668 < UnknownInlinedFun xonly.rs:73 < hop_1 walk.rs:623 < walk walk.rs:664` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `basis_e src/relation.rs:288 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `ext_decode lib.rs:871 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `free :` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424 < RawVec> mod.rs:825` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424 < UnknownInlinedFun mod.rs:825` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `free : < UnknownInlinedFun mod.rs:876 < UnknownInlinedFun mod.rs:424 < drop_glue mod.rs:825` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `free : < walk walk.rs:718` | `p248` 352, `p324` 352, `p376` 353, `p500` 352 |
| UninitCondition | `inv lib.rs:792 <  order.rs:68 <  walk.rs:541 < walk walk.rs:718` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `inv lib.rs:792 <  xonly.rs:324 <  walk.rs:535 < walk walk.rs:690` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `inv lib.rs:792 < coefficient xonly.rs:80 < hop_1 walk.rs:636 < walk walk.rs:664` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `inv lib.rs:792 < coefficient xonly.rs:80 < walk walk.rs:711` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitValue | `kernel walk.rs:438 < hop_1 walk.rs:625 < walk walk.rs:664` | `p248` 352 |
| UninitCondition | `lesser order.rs:39 <  walk.rs:536 < walk walk.rs:690` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `multiple_index src/basis.rs:199 <  walk.rs:262 < walk walk.rs:726` | `p248` 164, `p324` 179, `p376` 182, `p500` 171, `p664` 188 |
| UninitCondition | `order_e src/relation.rs:295 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitValue | `row_1_direction walk.rs:0 < hop_1 walk.rs:624 < walk walk.rs:664` | `p248` 352 |
| UninitCondition | `row_3_sign walk.rs:490 < hop_1 walk.rs:637 < walk walk.rs:664` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `row_4_second_point walk.rs:508 < walk walk.rs:682` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 <  order.rs:65 <  walk.rs:541 < walk walk.rs:718` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 <  order.rs:68 <  walk.rs:541 < walk walk.rs:718` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 <  walk.rs:262 < walk walk.rs:726` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 <  xonly.rs:323 <  walk.rs:535 < walk walk.rs:690` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 <  xonly.rs:324 <  walk.rs:535 < walk walk.rs:690` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 < coefficient xonly.rs:80 < hop_1 walk.rs:636 < walk walk.rs:664` | `p248` 352 |
| UninitCondition | `set_div src/fp_gen.rs:1077 < two_torsion_roots order.rs:54 <  order.rs:64 <  walk.rs:541` | `p248` 352 |
| UninitCondition | `span_e src/relation.rs:302 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `sqrt lib.rs:802 <  order.rs:65 <  walk.rs:541 < walk walk.rs:718` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `sqrt lib.rs:802 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `sqrt lib.rs:802 <  xonly.rs:323 <  walk.rs:535 < walk walk.rs:690` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `sqrt lib.rs:802 < two_torsion_roots order.rs:54 <  order.rs:64 <  walk.rs:541` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `then_some bool.rs:37 <  walk.rs:262 < walk walk.rs:726` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `two_isogeny_codomain xonly.rs:240 <  xonly.rs:286 <  xonly.rs:298` | `p248` 352, `p324` 352, `p376` 353, `p500` 352 |
| UninitCondition | `two_isogeny_codomain xonly.rs:240 <  xonly.rs:286 <  xonly.rs:300` | `p248` 352, `p324` 352, `p376` 353, `p500` 352 |
| UninitCondition | `walk walk.rs:648` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `walk walk.rs:671` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
| UninitCondition | `walk walk.rs:714` | `p248` 352, `p324` 352, `p376` 353, `p500` 352, `p664` 352 |
