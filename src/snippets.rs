pub async fn login(
    &self,
    login_request: LoginRequest,
    user_agent: String,
) -> Result<TokenPair, Error> {
    let logged_user = match self.repo.get_login_user(&login_request).await {
        Ok(logged_user) => logged_user,
        Err(error) => return Err(ErrorInternalServerError(error)),
    };

    let parsed_hash = PasswordHash::new(&logged_user.password)
        .map_err(|error| ErrorInternalServerError(error))?;

    let is_verified = Argon2::default()
        .verify_password(login_request.password.as_bytes(), &parsed_hash)
        .is_ok();

    if !is_verified {
        return Err(ErrorPreconditionFailed("Wrong username or password"));
    }

    let tokens = generate_tokens(logged_user.clone().into())?;

    let access_token_hash = Argon2::default()
        .hash_password(
            tokens.access_token.as_bytes(),
            &SaltString::generate(&mut OsRng),
        )
        .map_err(|error| ErrorInternalServerError(error))?
        .to_string();
    let refresh_token_hash = Argon2::default()
        .hash_password(
            tokens.refresh_token.as_bytes(),
            &SaltString::generate(&mut OsRng),
        )
        .map_err(|error| ErrorInternalServerError(error))?
        .to_string();

    let hashed_tokens = TokenPair {
        access_token: access_token_hash,
        refresh_token: refresh_token_hash,
    };

    self.repo
        .save_tokens_hash(hashed_tokens, logged_user.id, user_agent)
        .await
        .map_err(|error| ErrorInternalServerError(error))?;

    Ok(tokens)
}
