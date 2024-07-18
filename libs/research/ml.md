# Research ML submodule plan

Own feature/label recording contracts, leakage-safe temporal linkage, dataset schema/provenance, splits, artifact registry metadata, ONNX validation, and the model inference port. Training implementations are external/native plugins. `model_governance` owns approval, signed deployment, champion/challenger and shadow promotion, live feature/prediction/outcome drift, rollback and retirement.

Feature names/types/order, missing handling, normalization/preprocessing, label task/class mapping, prediction horizon, and availability time are explicit. Datasets use Arrow/Parquet, not CSV as canonical storage; CSV remains compatibility export. Artifacts contain model/preprocessing/schema versions and training/evaluation provenance.

Port Jesse gather/train/load/predict/proba behavior and binary/multiclass/regression reports. Initially arbitrary sklearn training uses `ml-trainer`; ONNX Runtime handles approved live inference; MLpack may add native trainers. Tests cover leakage, schema drift, feature order, unsupported ONNX operators, parity with trainer output, corrupted/untrusted models, and deterministic inference.
