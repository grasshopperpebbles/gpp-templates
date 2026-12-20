import { useEffect, useState } from 'react';
import { View, Text, TextInput, TouchableOpacity } from 'react-native';
import { Link } from 'expo-router';
import { useAuth } from '@/lib/auth';

export default function SignInScreen() {
  const { signIn, notice, clearNotice } = useAuth();
  // Shown once: the note stays on this screen until the person leaves it.
  const [note] = useState(notice);
  useEffect(() => {
    if (notice) clearNotice();
  }, [notice, clearNotice]);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function onSubmit() {
    setBusy(true);
    setError(null);
    try {
      await signIn(email.trim(), password);
    } catch (e) {
      setError(e instanceof Error ? e.message : 'Something went wrong. Please try again.');
      setBusy(false);
    }
  }

  return (
    <View className="flex-1 bg-white p-6 justify-center">
      <Text className="text-3xl font-bold text-gray-900 mb-6">Welcome back</Text>
      {note && !error ? <Text className="text-gray-700 mb-3">{note}</Text> : null}
      <TextInput
        className="border border-gray-300 rounded-lg px-3 py-3 mb-3"
        placeholder="Email"
        autoCapitalize="none"
        autoComplete="email"
        keyboardType="email-address"
        value={email}
        onChangeText={setEmail}
      />
      <TextInput
        className="border border-gray-300 rounded-lg px-3 py-3 mb-3"
        placeholder="Password"
        secureTextEntry
        autoComplete="password"
        value={password}
        onChangeText={setPassword}
        onSubmitEditing={onSubmit}
      />
      {error ? <Text className="text-red-600 mb-3">{error}</Text> : null}
      <TouchableOpacity
        className="bg-blue-500 py-3 rounded-lg items-center"
        onPress={onSubmit}
        disabled={busy}
      >
        <Text className="text-white font-semibold">{busy ? 'Signing in…' : 'Sign in'}</Text>
      </TouchableOpacity>
      <Link href="/create-account" className="text-blue-500 text-center mt-6">
        New here? Create an account
      </Link>
    </View>
  );
}
