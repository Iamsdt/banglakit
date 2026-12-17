def pytest_configure(config):
    config.addinivalue_line("markers", "parity: compare banglakit against csebuetnlp (needs bench venv)")
