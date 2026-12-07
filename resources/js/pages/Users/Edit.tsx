import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface User {
    id: number;
    name: string;
    email: string;
    role: string;
}

interface Props {
    target: User;
    can: {
        admin: boolean;
        is_superadmin: boolean;
    };
}

export default function Edit({ target, can }: Props) {
    const roleSelectable = can.is_superadmin;

    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Ubah pengguna</h1>

            <Form action={`/users/${target.id}`} method="put" className="max-w-md space-y-4">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="name" className="block text-sm font-medium">
                                Nama
                            </label>
                            <input
                                id="name"
                                type="text"
                                name="name"
                                defaultValue={target.name}
                                className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                            />
                            {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                        </div>

                        <div>
                            <label htmlFor="email" className="block text-sm font-medium">
                                Email
                            </label>
                            <input
                                id="email"
                                type="email"
                                name="email"
                                defaultValue={target.email}
                                className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                            />
                            {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                        </div>

                        {roleSelectable && (
                            <div>
                                <label htmlFor="role" className="block text-sm font-medium">
                                    Role
                                </label>
                                <select
                                    id="role"
                                    name="role"
                                    defaultValue={target.role}
                                    className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                                >
                                    <option value="user">User</option>
                                    {can.admin && <option value="admin">Admin</option>}
                                </select>
                            </div>
                        )}

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-gray-900 px-4 py-2 text-sm text-white disabled:opacity-50"
                        >
                            {processing ? 'Menyimpan...' : 'Simpan'}
                        </button>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
