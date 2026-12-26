PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
SCRIPT := $(abspath scripts/mdsg)

.PHONY: install-local uninstall-local test

install-local:
	@mkdir -p "$(BINDIR)"
	@chmod +x "$(SCRIPT)"
	@ln -sfn "$(SCRIPT)" "$(BINDIR)/mdsg"
	@echo "Installed mdsg -> $(BINDIR)/mdsg"

uninstall-local:
	@rm -f "$(BINDIR)/mdsg"
	@echo "Removed $(BINDIR)/mdsg"

test:
	@python3 -m unittest discover -s scripts -p "test_*.py" -v
