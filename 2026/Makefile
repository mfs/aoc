README.md:
	scripts/readme.sh

%:
	cargo run --bin $@

%-test:
	cargo test --bin $*

.PHONY: README.md

%-bench:
	cargo bench --bench $*
