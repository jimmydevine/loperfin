PREFIX = $(HOME)/.local
BINDIR = $(PREFIX)/bin
ETCDIR = $(PREFIX)/etc/loperfin
DATADIR = $(PREFIX)/share/loperfin
SYSTEMD_USER_DIR = $(HOME)/.config/systemd/user

.PHONY: build install install-config install-frontend install-service uninstall clean

build:
	cargo build --release

install: build install-config install-frontend install-service
	install -d $(BINDIR)
	install -m 755 target/release/loperfin $(BINDIR)/loperfin
	install -m 755 target/release/bankutil $(BINDIR)/bankutil
	@echo ""
	@echo "Installed loperfin to $(PREFIX)"
	@echo ""
	@echo "Next steps:"
	@echo "  1. Edit $(ETCDIR)/config.toml with your MySQL and SMTP settings"
	@echo "  2. Start the service:  systemctl --user enable --now loperfin"
	@echo "  3. Check status:       systemctl --user status loperfin"
	@echo "  4. View logs:          journalctl --user -u loperfin -f"

install-config:
	install -d $(ETCDIR)
	@if [ ! -f $(ETCDIR)/config.toml ]; then \
		install -m 600 config.toml $(ETCDIR)/config.toml; \
		echo "Installed default config to $(ETCDIR)/config.toml"; \
	else \
		echo "Config already exists at $(ETCDIR)/config.toml, not overwriting"; \
	fi

install-frontend:
	install -d $(DATADIR)/frontend/css $(DATADIR)/frontend/js
	install -m 644 frontend/*.html $(DATADIR)/frontend/
	install -m 644 frontend/css/*.css $(DATADIR)/frontend/css/
	install -m 644 frontend/js/*.js $(DATADIR)/frontend/js/

install-service:
	install -d $(SYSTEMD_USER_DIR)
	install -m 644 loperfin.service $(SYSTEMD_USER_DIR)/loperfin.service
	systemctl --user daemon-reload

uninstall:
	systemctl --user stop loperfin 2>/dev/null || true
	systemctl --user disable loperfin 2>/dev/null || true
	rm -f $(BINDIR)/loperfin
	rm -f $(BINDIR)/bankutil
	rm -f $(SYSTEMD_USER_DIR)/loperfin.service
	rm -rf $(DATADIR)
	systemctl --user daemon-reload
	@echo "Uninstalled loperfin (config preserved at $(ETCDIR))"

clean:
	cargo clean
