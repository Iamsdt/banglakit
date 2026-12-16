def pytest_configure(config):
    config.addinivalue_line(
        "markers",
        "rules: needs the real rule implementations (deselect with -m 'not rules')",
    )
