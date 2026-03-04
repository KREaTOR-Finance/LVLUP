import React from "react";
import { createBottomTabNavigator } from "@react-navigation/bottom-tabs";
import MaterialCommunityIcons from "@expo/vector-icons/MaterialCommunityIcons";
import { MineScreen } from "../screens/MineScreen";
import { StakeScreen } from "../screens/StakeScreen";
import { VaultScreen } from "../screens/VaultScreen";
import { ProfileScreen } from "../screens/ProfileScreen";
import { colors } from "@lvlup/brand";

export type RootTabParamList = {
  Mine: undefined;
  Stake: undefined;
  Vault: undefined;
  Profile: undefined;
};

const Tab = createBottomTabNavigator<RootTabParamList>();

const iconMap: Record<keyof RootTabParamList, keyof typeof MaterialCommunityIcons.glyphMap> = {
  Mine: "view-grid",
  Stake: "bank",
  Vault: "shield-lock",
  Profile: "bird"
};

export function RootNavigator() {
  return (
    <Tab.Navigator
      screenOptions={({ route }: { route: { name: string } }) => ({
        headerShown: false,
        tabBarStyle: { backgroundColor: colors.deepCharcoal, borderTopColor: colors.surfaceGray },
        tabBarActiveTintColor: colors.arrowGreen,
        tabBarInactiveTintColor: colors.textSecondary,
        tabBarIcon: ({ color, size }: { color: string; size: number }) => (
          <MaterialCommunityIcons
            name={iconMap[route.name as keyof RootTabParamList]}
            color={color}
            size={size}
          />
        )
      })}
    >
      <Tab.Screen name="Mine" component={MineScreen} />
      <Tab.Screen name="Stake" component={StakeScreen} />
      <Tab.Screen name="Vault" component={VaultScreen} />
      <Tab.Screen name="Profile" component={ProfileScreen} />
    </Tab.Navigator>
  );
}
