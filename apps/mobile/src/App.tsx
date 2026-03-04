import React from "react";
import { StatusBar } from "expo-status-bar";
import { NavigationContainer, DarkTheme } from "@react-navigation/native";
import { PaperProvider } from "react-native-paper";
import { RootNavigator } from "./navigation/RootNavigator";
import { appTheme, navTheme } from "./theme";

export default function App() {
  return (
    <PaperProvider theme={appTheme}>
      <NavigationContainer theme={navTheme ?? DarkTheme}>
        <StatusBar style="light" />
        <RootNavigator />
      </NavigationContainer>
    </PaperProvider>
  );
}

