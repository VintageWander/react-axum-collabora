import type { Login } from "@/modules/auth/models/Login";
import { useLogin } from "@/modules/auth/routes/login";
import { Button, Group, Stack, Text, TextInput, Title } from "@mantine/core";
import { notifications } from "@mantine/notifications";
import { useState } from "react";
import { z } from "zod/v4";

const loginSchema = z.strictObject({
  email: z.email(),
  password: z.string().min(8),
});

type LoginSchema = z.infer<typeof loginSchema>;

export default () => {
  const [formState, setFormState] = useState<LoginSchema>({
    email: "",
    password: "",
  });

  const { mutateAsync: login, isPending } = useLogin();

  const handleLogin = async () => {
    const result = loginSchema.safeParse(formState);

    if (!result.success) {
      notifications.show({
        title: "Error",
        message: result.error.issues.map((issue) => issue.message).join(", "),
        color: "red",
      });
      return;
    }

    await login(result.data satisfies Login);
  };

  return (
    <Stack>
      <Title>Login</Title>
      <Group>
        <Text>Email</Text>
        <TextInput
          placeholder="Enter your email"
          value={formState.email}
          onChange={(e) =>
            setFormState({ ...formState, email: e.target.value })
          }
          error={
            formState.email.length >= 2
              ? z.email().safeParse(formState.email).error?.issues[0].message
              : ""
          }
        />
      </Group>
      <Group>
        <Text>Password</Text>
        <TextInput
          placeholder="Enter your password"
          value={formState.password}
          onChange={(e) =>
            setFormState({ ...formState, password: e.target.value })
          }
          error={
            formState.password.length >= 2
              ? z
                  .string()
                  .min(8, "Password must be at least 8 characters long")
                  .safeParse(formState.password).error?.issues[0].message
              : ""
          }
        />
      </Group>
      <Group>
        <Button color="green" onClick={handleLogin} loading={isPending}>
          Login
        </Button>
      </Group>
    </Stack>
  );
};
