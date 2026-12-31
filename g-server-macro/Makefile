### Prerequisite:
# - cargo-llvm-cov: cargo install cargo-llvm-cov

WORKSPACE_MANIFEST := Cargo.toml
PACKAGE := g-server-macro

OUT_DIR := target/coverage
OUT_FILE := $(OUT_DIR)/lcov.info
MIN_COVERAGE ?= 95

.PHONY: check test lcov html branch all

check:
	@echo "Running crate: $(PACKAGE)"
	@cargo check --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features
	@cargo clippy --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features
	@cargo doc --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features

test:
	@echo "Running tests for $(PACKAGE)..."
	@cargo test --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features
	@cargo test --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) -q --doc --all-features

lcov:
	@echo "Generating lcov.info for $(PACKAGE)..."
	@mkdir -p $(OUT_DIR)
	@cargo llvm-cov --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) test --all-features \
		--output-path $(OUT_FILE) \
		--lcov \
		--fail-under-lines $(MIN_COVERAGE) \
		--ignore-filename-regex \
			"_test\.rs$$|tests/|examples/"

html:
	@echo "Generating html coverage report for $(PACKAGE)..."
	@mkdir -p $(OUT_DIR)
	@cargo llvm-cov --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) test --all-features \
		--output-dir $(OUT_DIR) \
		--open \
		--ignore-filename-regex \
			"_test\.rs$$|tests/|examples/"

branch:
	@echo "Generating branch coverage for $(PACKAGE)..."
	@mkdir -p $(OUT_DIR)
	@cargo +nightly llvm-cov --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) test --all-features \
		--output-dir $(OUT_DIR) \
		--open \
		--branch \
		--ignore-filename-regex \
			"_test\.rs$$|tests/|examples/"

all:
	@echo "Running all checks for $(PACKAGE)..."
	@echo "Running cargo check---------------------------------------------"
	@cargo check --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features
	@echo "Running formatting----------------------------------------------"
	@cargo fmt --manifest-path $(WORKSPACE_MANIFEST) --package $(PACKAGE)
	@echo "Running clippy--------------------------------------------------"
	@cargo clippy --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features
	@echo "Running doc-----------------------------------------------------"
	@cargo doc --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) --all-features --no-deps
	@echo "Running tests---------------------------------------------------"
	@cargo test --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) -q --all-features
	@cargo test --manifest-path $(WORKSPACE_MANIFEST) -p $(PACKAGE) -q --doc --all-features
