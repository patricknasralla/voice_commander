# sherpa-onnx for speech recognition; `ort` deferred until Cleanup exists

Speech recognition runs through sherpa-onnx rather than raw ONNX Runtime (`ort`). With `ort` we would own the log-mel frontend (which must exactly match NeMo's preprocessing or accuracy silently degrades), the transducer decode loop, and Vocabulary biasing via beam search with a context graph; sherpa-onnx ships all of these. `ort` was argued for on the grounds that the future Cleanup model would use it, avoiding two bundled ONNX Runtimes — rejected as designing for a feature that does not yet exist.

## Consequences

- When Cleanup is built, revisit: either run it through sherpa-onnx, adopt `ort` alongside (watch for duplicate ONNX Runtime linkage), or migrate speech recognition to `ort`. The Parakeet/ASR landscape may have moved by then.
