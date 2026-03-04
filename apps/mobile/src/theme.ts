import { colors } from "@lvlup/brand";
import { MD3DarkTheme } from "react-native-paper";
import { DarkTheme } from "@react-navigation/native";

export const appTheme = {
  ...MD3DarkTheme,
  colors: {
    ...MD3DarkTheme.colors,
    primary: colors.arrowGreen,
    secondary: colors.accentPurple,
    surface: colors.deepCharcoal,
    background: colors.ravenBlack,
    error: colors.error
  }
};

export const navTheme = {
  ...DarkTheme,
  colors: {
    ...DarkTheme.colors,
    background: colors.ravenBlack,
    card: colors.deepCharcoal,
    primary: colors.arrowGreen,
    text: colors.textPrimary,
    border: colors.surfaceGray
  }
};

