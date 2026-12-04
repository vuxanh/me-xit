pub const SELECT_USER_PASSWORD_BY_USERNAME: &str = "
SELECT password_hash
FROM   users
WHERE  username = $1
";

pub const CREATE_USER: &str = "
INSERT INTO users
            (id,
             username,
             password_hash,
             created_at)
VALUES      ($1,
             $2,
             $3,
             $4)  
";

pub const SELECT_USER_PROFILE_BY_USERNAME: &str = "
SELECT username,
       display_name,
       avatar
FROM   users
WHERE  username = $1  
";

pub const UPDATE_USER_BY_ID: &str = "
UPDATE users SET
SET
  username = $2,
  password_hash = $3,
  created_at = $4,
  display_name = $5,
  avatar_image_id = $6,
WHERE
  id = $1
";

pub const CREATE_IMAGE: &str = "
INSERT INTO images
            (id,
             uploaded_by,
             object_key,
             mime_type,
             file_size_bytes,
             width,
             height,
             purpose)
VALUES      ( $1,
              $2,
              $3,
              $4,
              $5,
              $6,
              $7,
              $8 )
RETURNING   id
";
