import React, { useEffect, useState } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { Button, Card, Text } from "react-native-paper";
import { colors } from "@lvlup/brand";
import { SeekerCard } from "../components/SeekerCard";
import { useWalletConnection } from "../hooks/useWalletConnection";
import { ProtocolService } from "../services/protocolService";

type Profile = Awaited<ReturnType<typeof ProtocolService.fetchUserProfile>>;

export function ProfileScreen() {
  const wallet = useWalletConnection();
  const [profile, setProfile] = useState<Profile | null>(null);

  useEffect(() => {
    void ProtocolService.fetchUserProfile().then(setProfile);
  }, []);

  return (
    <ScrollView style={styles.container} contentContainerStyle={styles.content}>
      <SeekerCard
        title="Hunter Profile"
        subtitle="Track your Seeker level, rounds played, and protocol rewards."
      />

      <Card style={styles.card}>
        <Card.Title title="Wallet Session" />
        <Card.Content>
          <Text style={styles.row}>
            Address: {wallet.address ? wallet.address : "Not connected"}
          </Text>
          {wallet.isConnected ? (
            <Button mode="outlined" onPress={wallet.disconnect}>
              Disconnect
            </Button>
          ) : (
            <Button mode="contained" onPress={() => void wallet.connect()} loading={wallet.isConnecting}>
              Connect Mobile Wallet
            </Button>
          )}
        </Card.Content>
      </Card>

      <Card style={styles.card}>
        <Card.Title title="On-Chain Profile" />
        <Card.Content>
          <Text style={styles.row}>Level: {profile?.level ?? 0}</Text>
          <Text style={styles.row}>XP: {profile?.xp ?? 0}</Text>
          <Text style={styles.row}>Rounds played: {profile?.roundsPlayed ?? 0}</Text>
          <Text style={styles.row}>Wins: {profile?.wins ?? 0}</Text>
          <Text style={styles.row}>LVLUP mined: {profile?.lvlupMined ?? 0}</Text>
          <Text style={styles.row}>SKR claimed: {profile?.skrClaimed ?? 0}</Text>
        </Card.Content>
      </Card>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: { flex: 1, backgroundColor: colors.ravenBlack },
  content: { padding: 16 },
  card: { marginBottom: 12, backgroundColor: colors.deepCharcoal },
  row: { color: colors.textSecondary, marginBottom: 6 }
});

