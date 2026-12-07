import { Form } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface Props {
    can: {
        admin: boolean;
    };
}

export default function Create({ can }: Props) {
    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Tambah pengguna</h1>

            <Form action="/users" method="post" className="max-w-md space-y-4">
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
                                className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                            />
                            {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                        </div>

                        <div>
                            <label htmlFor="password" className="block text-sm font-medium">
                                Password
                            </label>
                            <input
                                id="password"
                                type="password"
                                name="password"
                                className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                            />
                            {errors.password && <p className="mt-1 text-sm text-red-600">{errors.password}</p>}
                        </div>

                        <div>
                            <label htmlFor="password_confirmation" className="block text-sm font-medium">
                                Konfirmasi password
                            </label>
                            <input
                                id="password_confirmation"
                                type="password"
                                name="password_confirmation"
                                className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                            />
                        </div>

                        {can.admin && (
                            <div>
                                <label htmlFor="role" className="block text-sm font-medium">
                                    Role
                                </label>
                                <select
                                    id="role"
                                    name="role"
                                    className="mt-1 w-full rounded border border-gray-300 px-3 py-2 text-sm"
                                >
                                    <option value="user">User</option>
                                    <option value="admin">Admin</option>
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
