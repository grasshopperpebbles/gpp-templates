import { useEffect, useState } from 'react';
import { View, Text, TouchableOpacity } from 'react-native';
import { api, useAuth } from '@/lib/auth';

export default function HomeScreen() {
  const { signOut, signInAgain } = useAuth();
  const [name, setName] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    api.me().then(
      (user) => {
        if (!cancelled) setName(user.name);
      },
      (e) => {
        if (cancelled) return;
        // If the sign-in has run out, send the person back to the sign-in screen.
        if (e instanceof Error && e.name === 'SignedOut') signInAgain();
        else setError(e instanceof Error ? e.message : 'Something went wrong. Please try again.');
      }
    );
    return () => {
      cancelled = true;
    };
  }, [signInAgain]);

  return (
    <View className="flex-1 bg-white p-6">
      <Text className="text-3xl font-bold text-gray-900 mb-2">Home</Text>
      {name ? <Text className="text-gray-700 mb-6">Signed in as {name}</Text> : null}
      {error ? <Text className="text-red-600 mb-6">{error}</Text> : null}
      <TouchableOpacity className="bg-gray-900 py-3 rounded-lg items-center" onPress={signOut}>
        <Text className="text-white font-semibold">Sign out</Text>
      </TouchableOpacity>
    </View>
  );
}
