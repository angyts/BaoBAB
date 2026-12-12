// Standard Ethereum JSON-RPC (EIP-1474); read-only, no signing or secrets.
export const networks = Object.freeze({
  mainnet: { name: 'Ethereum Mainnet', chainId: 1, rpc: 'https://ethereum-rpc.publicnode.com' },
  anvil: { name: 'Local Anvil (test only)', chainId: 31337, rpc: 'http://127.0.0.1:8545' },
  sepolia: { name: 'Sepolia', chainId: 11155111, rpc: 'https://ethereum-sepolia-rpc.publicnode.com' }
});
export function parseAddress(line) {
  return /(?:\[RECEIVE\] Sepolia address:|Wallet verified:|Restored wallet verified:)\s*(0x[0-9a-fA-F]{40})(?![0-9a-fA-F])/.exec(line)?.[1] ?? null;
}
export function formatEth(hex) {
  if (!/^0x(?:0|[1-9a-fA-F][0-9a-fA-F]*)$/.test(hex)) throw new Error('Invalid balance quantity');
  const n = BigInt(hex), unit = 10n ** 18n;
  return String(n / unit) + ((n % unit) ? '.' + String(n % unit).padStart(18,'0').replace(/0+$/,'') : '');
}
export async function getBalance(network, endpoint, address, request = fetch) {
  if (!/^0x[0-9a-fA-F]{40}$/.test(address)) throw new Error('Invalid address');
  const url = new URL(endpoint);
  if (url.protocol !== 'https:' && !(url.protocol === 'http:' && ['localhost','127.0.0.1','[::1]'].includes(url.hostname))) throw new Error('Use HTTPS or a local HTTP RPC');
  if (url.username || url.password) throw new Error('RPC URL credentials are unsupported');
  async function rpc(method, params, id) {
    const response = await request(url.href, {method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({jsonrpc:'2.0',id,method,params}), signal:AbortSignal.timeout(15000), credentials:'omit', redirect:'error'});
    if (!response.ok) throw new Error('RPC HTTP '+response.status);
    const data = await response.json();
    if (data.jsonrpc !== '2.0' || data.id !== id || data.error || typeof data.result !== 'string') throw new Error('Invalid or failed RPC response');
    return data.result;
  }
  const chain = await rpc('eth_chainId',[],1);
  if (!/^0x[0-9a-fA-F]+$/.test(chain) || BigInt(chain) !== BigInt(network.chainId)) throw new Error('RPC chain ID does not match selected network');
  return formatEth(await rpc('eth_getBalance',[address,'latest'],2));
}
