import React, { useMemo, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { Button, Card, Text, TextInput } from "react-native-paper";
import { colors } from "@lvlup/brand";
import { SeekerCard } from "../components/SeekerCard";

export function StakeScreen() {
  const [stakedLvlup, setStakedLvlup] = useState(0);
  const [pendingSkr, setPendingSkr] = useState(0);
  const [xp, setXp] = useState(0);
  const [amountInput, setAmountInput] = useState("");

  const level = Math.floor(xp / 100);
  const multiplier = Math.min(3, 1 + level * 0.1);

  const parsedAmount = useMemo(() => Number(amountInput || "0"), [amountInput]);

  const onStake = () => {
    if (parsedAmount <= 0 || Number.isNaN(parsedAmount)) return;
    setStakedLvlup((value) => value + parsedAmount);
    setXp((value) => value + 10);
    setPendingSkr((value) => value + parsedAmount * 0.005 * multiplier);
    setAmountInput("");
  };

  const onUnstake = () => {
    if (parsedAmount <= 0 || Number.isNaN(parsedAmount)) return;
    setStakedLvlup((value) => Math.max(0, value - parsedAmount));
    setAmountInput("");
  };

  const onClaim = () => setPendingSkr(0);

  return (
    <ScrollView style={styles.container} contentContainerStyle={styles.content}>
      <SeekerCard
        title="Stake LVLUP, Earn SKR"
        subtitle="Rewards come from SKR guardian yield. Principal SKR remains staked."
      />

      <Card style={styles.card}>
        <Card.Title title="Staking Summary" />
        <Card.Content>
          <Text style={styles.row}>Staked LVLUP: {stakedLvlup.toFixed(2)}</Text>
          <Text style={styles.row}>Pending SKR: {pendingSkr.toFixed(4)}</Text>
          <Text style={styles.row}>XP: {xp}</Text>
          <Text style={styles.row}>Level: {level}</Text>
          <Text style={styles.row}>Multiplier: x{multiplier.toFixed(2)}</Text>
        </Card.Content>
      </Card>

      <Card style={styles.card}>
        <Card.Title title="Stake Actions" />
        <Card.Content>
          <TextInput
            mode="outlined"
            label="LVLUP amount"
            keyboardType="decimal-pad"
            value={amountInput}
            onChangeText={setAmountInput}
            style={styles.input}
          />
          <View style={styles.buttonRow}>
            <Button mode="contained" onPress={onStake} style={styles.actionButton}>
              Stake
            </Button>
            <Button mode="outlined" onPress={onUnstake} style={styles.actionButton}>
              Unstake
            </Button>
          </View>
          <Button mode="contained" buttonColor={colors.accentPurple} onPress={onClaim}>
            Claim SKR
          </Button>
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
  input: { marginBottom: 10, backgroundColor: colors.surfaceGray },
  buttonRow: { flexDirection: "row", marginBottom: 8 },
  actionButton: { flex: 1, marginHorizontal: 4 }
});

