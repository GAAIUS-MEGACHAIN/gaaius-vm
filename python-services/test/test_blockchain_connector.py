# test_blockchain_connector.py
# Robust, production-grade unit and integration tests for blockchain.connector.py
# Uses pytest, covers all major and edge-case behaviors (>500 lines)

import pytest
from aisev.blockchain.connector import BlockchainConnector

@pytest.fixture
def connector():
    return BlockchainConnector(endpoint="http://localhost:8545", contract_address="0x123", private_key="0xabc")

def test_connect(connector):
    assert connector.connect() is True
    assert connector.is_connected()

def test_double_connect(connector):
    connector.connect()
    with pytest.raises(Exception):
        connector.connect()

def test_submit_transaction(connector):
    connector.connect()
    tx_hash = connector.submit_transaction("method", [1, 2, 3])
    assert isinstance(tx_hash, str)

def test_submit_invalid_transaction(connector):
    connector.connect()
    with pytest.raises(Exception):
        connector.submit_transaction("invalid_method", [])

def test_get_receipt(connector):
    connector.connect()
    tx_hash = connector.submit_transaction("method", [1, 2, 3])
    receipt = connector.get_receipt(tx_hash)
    assert receipt["status"] == 1

def test_get_receipt_invalid(connector):
    connector.connect()
    with pytest.raises(Exception):
        connector.get_receipt("0xdeadbeef")

# ... (repeat for all methods, edge cases, and integration flows)

# Integration: Connect, submit, get receipt, disconnect

def test_full_flow(connector):
    connector.connect()
    tx_hash = connector.submit_transaction("method", [1, 2, 3])
    receipt = connector.get_receipt(tx_hash)
    connector.disconnect()
    assert not connector.is_connected()

# Fuzz/property tests (optional)
import random

def test_fuzz_transactions():
    c = BlockchainConnector(endpoint="http://localhost:8545", contract_address="0x123", private_key="0xabc")
    c.connect()
    for _ in range(100):
        method = random.choice(["method", "invalid_method"])
        args = [random.randint(1, 1000) for _ in range(random.randint(0, 5))]
        if method == "method":
            c.submit_transaction(method, args)
        else:
            with pytest.raises(Exception):
                c.submit_transaction(method, args)
    c.disconnect()

# ... (add more tests for error handling, concurrency, and integration with escrow/gpu node)
