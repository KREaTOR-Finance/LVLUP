import React from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { Text } from "react-native-paper";
import { colors } from "@lvlup/brand";

type GridBlockProps = {
  index: number;
  selected: boolean;
  winning: boolean;
  onPress: () => void;
};

export function GridBlock({ index, selected, winning, onPress }: GridBlockProps) {
  return (
    <Pressable
      style={[
        styles.block,
        selected && styles.selected,
        winning && styles.winning,
        winning && selected && styles.winningSelected
      ]}
      onPress={onPress}
    >
      <View>
        <Text style={styles.label}>{index + 1}</Text>
      </View>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  block: {
    width: "18%",
    aspectRatio: 1,
    margin: "1%",
    borderRadius: 10,
    backgroundColor: colors.surfaceGray,
    alignItems: "center",
    justifyContent: "center",
    borderWidth: 1,
    borderColor: "#32323D"
  },
  selected: {
    borderColor: colors.arrowGreen,
    borderWidth: 2
  },
  winning: {
    borderColor: colors.ravenGold
  },
  winningSelected: {
    backgroundColor: "#3D350F"
  },
  label: {
    color: colors.textPrimary,
    fontWeight: "700"
  }
});

