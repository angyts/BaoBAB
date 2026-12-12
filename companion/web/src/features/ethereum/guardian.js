import { decodeFunctionData, parseAbi, encodeFunctionData, getAddress, maxUint256 } from 'viem';

const abi = parseAbi([
  'function transfer(address to, uint256 amount) returns (bool)',
  'function approve(address spender, uint256 amount) returns (bool)',
]);

// Host interpretation only. A selector is not proof of contract semantics.
export function inspectCall({ chainId, to, data = '0x', value = 0n }, trustedTokens = []) {
  const target = getAddress(to);
  const warnings = [];
  const base = { chainId, target, value: BigInt(value), authority: 'host-only', warnings };
  if (data === '0x') return { ...base, kind: 'native', warnings: ['Recipient may be a contract; execution not simulated'] };
  let decoded;
  try {
    decoded = decodeFunctionData({ abi, data });
    if (encodeFunctionData({ abi, ...decoded }).toLowerCase() !== data.toLowerCase()) throw new Error('Noncanonical calldata');
  } catch {
    return { ...base, kind: 'blind', warnings: ['Unknown or malformed calldata; meaning not verified'] };
  }
  const token = trustedTokens.find(t => t.chainId === chainId && getAddress(t.address) === target);
  if (!token) warnings.push('Unverified token identity and contract semantics');
  if (base.value !== 0n) warnings.push('Unexpected native currency attached');
  const [recipient, amount] = decoded.args;
  if (decoded.functionName === 'approve') {
    warnings.push('Approval permits spender to move tokens');
    if (amount === maxUint256) warnings.push('Unlimited allowance');
  }
  return { ...base, kind: decoded.functionName, recipient, amount, token: token?.symbol ?? null };
}
