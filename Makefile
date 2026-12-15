# Usage:
#   make test            -> every exercise
#   make test M=02       -> every exercise of module02
#   make test E=m02_ex01 -> one exercise
#   make lint M=02       -> clippy, warnings are errors
#   make fmt             -> check formatting

ifdef M
PKG := -p 'm$(M)_*'
endif
ifdef E
PKG := -p '$(E)'
endif

.PHONY: test lint fmt clean

test:
	cargo test $(PKG)

lint:
	cargo clippy $(PKG) --lib -- -D warnings

fmt:
	cargo fmt --all -- --check

clean:
	cargo clean
