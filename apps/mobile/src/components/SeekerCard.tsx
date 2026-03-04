import React from "react";
import { View, StyleSheet } from "react-native";
import { Card, Text } from "react-native-paper";
import { colors, seekerBrand } from "@lvlup/brand";
import MaterialCommunityIcons from "@expo/vector-icons/MaterialCommunityIcons";

type SeekerCardProps = {
  title: string;
  subtitle: string;
};

export function SeekerCard({ title, subtitle }: SeekerCardProps) {
  return (
    <Card style={styles.card}>
      <Card.Content style={styles.row}>
        <View style={styles.textWrap}>
          <Text variant="titleMedium">{title}</Text>
          <Text variant="bodyMedium" style={styles.subtitle}>
            {subtitle}
          </Text>
          <Text variant="labelSmall" style={styles.badge}>
            {seekerBrand.mascotName} • {seekerBrand.mascotSpecies}
          </Text>
        </View>
        <View style={styles.iconWrap}>
          <MaterialCommunityIcons name="bird" size={44} color={colors.ravenGold} />
        </View>
      </Card.Content>
    </Card>
  );
}

const styles = StyleSheet.create({
  card: {
    backgroundColor: colors.deepCharcoal,
    marginBottom: 12
  },
  row: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    gap: 12
  },
  textWrap: {
    flex: 1
  },
  subtitle: {
    color: colors.textSecondary,
    marginTop: 2
  },
  badge: {
    color: colors.arrowGreen,
    marginTop: 8
  },
  iconWrap: {
    width: 72,
    height: 72,
    borderRadius: 36,
    alignItems: "center",
    justifyContent: "center",
    backgroundColor: colors.surfaceGray
  }
});
