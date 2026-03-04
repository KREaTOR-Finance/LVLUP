import React, { useEffect, useMemo, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { Card, ProgressBar, Text } from "react-native-paper";
import { colors } from "@lvlup/brand";
import { SeekerCard } from "../components/SeekerCard";
import { ProtocolService } from "../services/protocolService";

type VaultStats = Awaited<ReturnType<typeof ProtocolService.fetchVaultStats>>;

export function VaultScreen() {
  const [stats, setStats] = useState<VaultStats | null>(null);

  useEffect(() => {
    void ProtocolService.fetchVaultStats().then(setStats);
  }, []);

  const progress = useMemo(() => {
    if (!stats) return 0;
    const usd = stats.liquidityReserveSol * 200;
    return Math.min(1, usd / stats.liquidityTargetUsd);
  }, [stats]);

  return (
    <ScrollView style={styles.container} contentContainerStyle={styles.content}>
      <SeekerCard
        title="Protocol Vault"
        subtitle="Loser SOL splits 50/50 to liquidity reserve and SKR staking fund."
      />

      <Card style={styles.card}>
        <Card.Title title="Treasury Buckets" />
        <Card.Content>
          <Text style={styles.row}>
            Liquidity Reserve: {stats?.liquidityReserveSol.toFixed(2) ?? "0.00"} SOL
          </Text>
          <Text style={styles.row}>
            SKR Staking Fund: {stats?.skrStakingFundSol.toFixed(2) ?? "0.00"} SOL
          </Text>
          <Text style={styles.row}>
            SKR Principal Staked: {stats?.skrPrincipal.toFixed(2) ?? "0.00"} SKR
          </Text>
          <Text style={styles.row}>
            SKR Yield Pending: {stats?.skrYieldPending.toFixed(2) ?? "0.00"} SKR
          </Text>
        </Card.Content>
      </Card>

      <Card style={styles.card}>
        <Card.Title title="Liquidity Trigger" subtitle="Target $100,000 reserve before LP creation" />
        <Card.Content>
          <ProgressBar progress={progress} color={colors.arrowGreen} style={styles.progress} />
          <View style={styles.progressRow}>
            <Text style={styles.row}>0%</Text>
            <Text style={styles.row}>{(progress * 100).toFixed(1)}%</Text>
          </View>
          <Text style={styles.row}>
            At trigger, 10% LVLUP supply is paired with reserve SOL to launch LP.
          </Text>
        </Card.Content>
      </Card>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: colors.ravenBlack },
  content: { padding: 16 },
  card: { marginBottom: 12, backgroundColor: colors.deepCharcoal },
  row: { color: colors.textSecondary, marginBottom: 4 },
  progress: { marginBottom: 8, backgroundColor: colors.surfaceGray },
  progressRow: {
    flexDirection: "row",
    justifyContent: "space-between",
    marginBottom: 6
  }
});

