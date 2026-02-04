-- Fix user_id column type from UUID to TEXT
-- Must drop all dependencies first

-- Drop FK from broker_connections
ALTER TABLE IF EXISTS broker_connections 
  DROP CONSTRAINT IF EXISTS broker_connections_snaptrade_user_id_fkey;

-- Drop self-referencing FK if any
ALTER TABLE snaptrade_users 
  DROP CONSTRAINT IF EXISTS snaptrade_users_user_id_fkey;

-- Drop all RLS policies on snaptrade_users
DROP POLICY IF EXISTS snaptrade_users_select_policy ON snaptrade_users;
DROP POLICY IF EXISTS snaptrade_users_insert_policy ON snaptrade_users;
DROP POLICY IF EXISTS snaptrade_users_update_policy ON snaptrade_users;
DROP POLICY IF EXISTS snaptrade_users_delete_policy ON snaptrade_users;
DROP POLICY IF EXISTS anon_access ON snaptrade_users;

-- Alter the column type
ALTER TABLE snaptrade_users 
  ALTER COLUMN user_id TYPE TEXT;

-- Recreate simple anon access policy
CREATE POLICY "anon_access" ON snaptrade_users FOR ALL USING (true);
