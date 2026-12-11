// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;
import "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// @notice Educational fixture, never a real stablecoin.
contract BaoBABDemoToken is ERC20 {
    constructor(address recipient) ERC20("BaoBAB Demo Token", "DEMO") {
        require(block.chainid == 31337 || block.chainid == 11155111, "Test chains only");
        _mint(recipient, 1000 * 10 ** 6);
    }
    function decimals() public pure override returns (uint8) {
        return 6;
    }
}
