# Changelog

## 0.2.0

### Fixed
- `ConservationBreakpoint::find` had the two branches of its search swapped and returned an end of the range. It now returns where the laws first fail.
- The filters resolved ties towards +1. Ties now keep the centre value or give 0.
- A NaN SNR, tolerance or threshold could pass. It no longer does.
- `sweep` could panic when its seeds wrapped to 0, and a zero `struct_corr_len` looped forever.

### Changed
- No more panics on odd inputs: unequal lengths give NaN, seed 0 is accepted, an even window acts as the next odd one, and `from_value` clamps. Three old tests that expected a panic now expect these.
- `sweep` takes at most 100,000 steps, `majority_multi_pass` at most 1,000 passes.
- `find` costs about 1,000 passes over the signal (it was 50).
