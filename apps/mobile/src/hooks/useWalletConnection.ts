import { useMemo, useState } from "react";
import { transact } from "@solana-mobile/mobile-wallet-adapter-protocol-web3js";

type WalletSession = {
  address: string | null;
  authToken: string | null;
};

export function useWalletConnection() {
  const [session, setSession] = useState<WalletSession>({
    address: null,
    authToken: null
  });
  const [isConnecting, setIsConnecting] = useState(false);

  async function connect() {
    setIsConnecting(true);
    try {
      const result = await transact(async (wallet: any) => {
        const auth = await wallet.authorize({
          cluster: "solana:devnet",
          identity: {
            name: "LEVEL UP",
            uri: "https://lvlup.finance",
            icon: "favicon.ico"
          }
        });
        const account = auth.accounts[0];
        const address = account?.address ?? account?.display_address ?? null;
        setSession({
          address,
          authToken: auth.auth_token ?? null
        });
        return address;
      });
      return result;
    } finally {
      setIsConnecting(false);
    }
  }

  async function disconnect() {
    setSession({
      address: null,
      authToken: null
    });
  }

  const isConnected = useMemo(() => Boolean(session.address), [session.address]);

  return {
    ...session,
    isConnecting,
    isConnected,
    connect,
    disconnect
  };
}

