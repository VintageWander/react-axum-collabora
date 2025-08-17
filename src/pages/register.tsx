import type { Register } from "@/modules/auth/models/Register";
import { useRegister } from "@/modules/auth/routes/register";
import { Button, Group, Stack, Text, TextInput, Title } from "@mantine/core";
import { notifications } from "@mantine/notifications";
import { useState } from "react";
import { z } from "zod/v4";

const registerSchema = z
  .strictObject({
    name: z.string().min(2),
    email: z.email(),
    password: z.string().min(8),
    confirmPassword: z.string().min(8),
  })
  .refine(({ password, confirmPassword }) => password === confirmPassword, {
    error: "Passwords do not match",
    path: ["confirmPassword"],
  });

type RegisterSchema = z.infer<typeof registerSchema>;

export default () => {
  const [formState, setFormState] = useState<RegisterSchema>({
    name: "",
    email: "",
    password: "",
    confirmPassword: "",
  });

  const { mutateAsync: register, isPending } = useRegister();

  const handleRegister = async () => {
    const result = registerSchema.safeParse(formState);

    if (!result.success) {
      notifications.show({
        title: "Error",
        message: result.error.issues.map((issue) => issue.message).join(", "),
        color: "red",
      });
      return;
    }

    await register(result.data satisfies Register);
  };

  return (
    <Stack>
      <Title>Register</Title>
      <Group>
        <Text>Name</Text>
        <TextInput
          placeholder="Enter your name"
          value={formState.name}
          onChange={(e) => setFormState({ ...formState, name: e.target.value })}
          error={
            formState.name.length >= 2
              ? z
                  .string()
                  .min(2, "Name must be at least 2 characters long")
                  .safeParse(formState.name).error?.issues[0].message
              : ""
          }
        />
      </Group>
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
        <Text>Confirm Password</Text>
        <TextInput
          placeholder="Confirm your password"
          value={formState.confirmPassword}
          onChange={(e) =>
            setFormState({ ...formState, confirmPassword: e.target.value })
          }
          error={
            formState.confirmPassword.length >= 2
              ? z
                  .string()
                  .min(8, "Password must be at least 8 characters long")
                  .refine((password) => password === formState.password, {
                    error: "Passwords do not match",
                    path: ["confirmPassword"],
                  })
                  .safeParse(formState.confirmPassword).error?.issues[0].message
              : ""
          }
        />
      </Group>
      <Group>
        <Button color="green" onClick={handleRegister} loading={isPending}>
          Register
        </Button>
      </Group>
    </Stack>
  );
};
