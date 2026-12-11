// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

/// Educational execution fixture. No token custody, payments or trading.
contract HoneypotSimulation {
    string public constant name = "BaoBAB Honeypot Demo";
    string public constant symbol = "HONEY-DEMO";
    uint256 public constant syntheticPrice = 1 ether;
    uint256 public constant simulatedLiquidity = 1000 ether;
    error SellRestricted();

    constructor() {
        require(block.chainid == 11155111 || block.chainid == 31337, "Test chains only");
    }

    function simulateBuy(uint256 amount) external pure returns (uint256) {
        require(amount > 0 && amount <= simulatedLiquidity, "Invalid demo amount");
        return amount;
    }

    function simulateSell(uint256 amount) external pure returns (uint256) {
        require(amount > 0, "Invalid demo amount");
        revert SellRestricted();
    }
}
