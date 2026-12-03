import {createContext} from 'react';
import type {usePublicQuotes} from './usePublicMarket';
import type {useFundSnapshotAssetsLocal} from './useFundSnapshotAssets';
import type {ValuationFx} from './assetHistoricalFx';
export const AssetMarketContext=createContext<(ReturnType<typeof usePublicQuotes>&{now:number;fx:ValuationFx})|null>(null);
export const FundMarketContext=createContext<{scope:string;value:ReturnType<typeof useFundSnapshotAssetsLocal>}|null>(null);
