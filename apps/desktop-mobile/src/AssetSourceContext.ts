import {createContext} from 'react';
export type BrokerAssetSource='ibkr'|'eastmoney';
export const AssetSourceContext=createContext<BrokerAssetSource|null>(null);
export const AssetLiveContext=createContext(true);
export const AssetSourceNavigationContext=createContext<((source:BrokerAssetSource|'funds')=>void)|null>(null);
