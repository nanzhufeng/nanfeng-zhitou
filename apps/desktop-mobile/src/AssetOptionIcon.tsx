import './asset-option-icon.css';
/** Official platform artwork and currency flags are bundled for offline menus. */
export function AssetOptionIcon({kind}:{kind:'ibkr'|'eastmoney'|'funds'|'USD'|'HKD'|'CNY'}){
 const flags:Record<string,string>={USD:'us',HKD:'hk',CNY:'cn'};
 const flag=flags[kind],file=flag?`flag-${flag}.svg`:`${kind==='funds'?'ccbfund':kind}.png`;
 return <img className={'asset-option-icon'+(flag?' asset-option-flag':'')} src={`/platform-logos/${file}`} alt="" aria-hidden="true" width="28" height={flag?21:28}/>;
}
