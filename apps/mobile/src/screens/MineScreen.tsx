import React, { useMemo, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { Button, Card, Text } from "react-native-paper";
import { colors } from "@lvlup/brand";
import { GridBlock } from "../components/GridBlock";
import { SeekerCard } from "../components/SeekerCard";
import { ProtocolService } from "../services/protocolService";

const ALL_BLOCKS = Array.from({ length: 25 }, (_, index) => index);

export function MineScreen() {
  const [selectedBlocks, setSelectedBlocks] = useState<number[]>([]);
  const [solPerBlock, setSolPerBlock] = useState(0.1);
  const [winningBlock, setWinningBlock] = useState<number | null>(null);
  const [lastOutcome, setLastOutcome] = useState<"win" | "loss" | null>(null);

  const preview = useMemo(
    () => ProtocolService.getMinePreview(selectedBlocks.length, solPerBlock),
    [selectedBlocks.length, solPerBlock]
  );

  const toggle = (index: number) => {
    setSelectedBlocks((current) =>
      current.includes(index) ? current.filter((item) => item !== index) : [...current, index]
    );
  };

  const simulateRound = () => {
    if (selectedBlocks.length === 0) {
      return;
    }
    const winner = Math.floor(Math.random() * 25);
    setWinningBlock(winner);
    setLastOutcome(selectedBlocks.includes(winner) ? "win" : "loss");
  };

  return (
    <ScrollView style={styles.container} contentContainerStyle={styles.content}>
      <SeekerCard
        title="Seeker's Grid Hunt"
        subtitle="Pick your blocks. Winners recover SOL and earn +10% LVLUP bonus."
      />

      <Card style={styles.card}>
        <Card.Title title="5x5 Mining Grid" subtitle="60 second rounds on-chain" />
        <Card.Content>
          <View style={styles.grid}>
            {ALL_BLOCKS.map((index) => (
              <GridBlock
                key={index}
                index={index}
                selected={selectedBlocks.includes(index)}
                winning={winningBlock === index}
                onPress={() => toggle(index)}
              />
            ))}
          </View>
        </Card.Content>
      </Card>

      <Card style={styles.card}>
        <Card.Title title="Round Controls" />
        <Card.Content>
          <View style={styles.presetRow}>
            {[0.1, 0.5, 1].map((value) => (
              <Button
                mode={solPerBlock === value ? "contained" : "outlined"}
                key={value}
                onPress={() => setSolPerBlock(value)}
                style={styles.presetButton}
              >
                {value} SOL
              </Button>
            ))}
          </View>

          <Text style={styles.previewText}>Selected blocks: {selectedBlocks.length}</Text>
          <Text style={styles.previewText}>SOL at risk: {preview.solAtRisk.toFixed(2)}</Text>
          <Text style={styles.previewText}>Base LVLUP: {preview.baseLvlup.toFixed(0)}</Text>
          <Text style={styles.previewText}>Winner LVLUP: {preview.winnerLvlup.toFixed(0)}</Text>

          <Button mode="contained" onPress={simulateRound} disabled={selectedBlocks.length === 0}>
            Enter Round
          </Button>
        </Card.Content>
      </Card>

      {lastOutcome && (
        <Card style={styles.card}>
          <Card.Title title={lastOutcome === "win" ? "Round Win" : "Round Loss"} />
          <Card.Content>
            <Text>
              Winning block: #{(winningBlock ?? 0) + 1}.{" "}
              {lastOutcome === "win"
                ? "You recover SOL stake and earn 10% bonus LVLUP."
                : "Your SOL moves to treasury split (50% liquidity / 50% SKR fund), and you still earn base LVLUP."}
            </Text>
          </Card.Content>
        </Card>
      )}
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: colors.ravenBlack
  },
  content: {
    padding: 16
  },
  card: {
    backgroundColor: colors.deepCharcoal,
    marginBottom: 12
  },
  grid: {
    flexDirection: "row",
    flexWrap: "wrap"
  },
  presetRow: {
    flexDirection: "row",
    marginBottom: 10
  },
  presetButton: {
    flex: 1,
    marginHorizontal: 4
  },
  previewText: {
    color: colors.textSecondary,
    marginBottom: 4
  }
});

