use crate::prelude::*;

#[driver_test(requires(sql), scenario(crate::scenarios::two_models))]
pub async fn count_empty_table(t: &mut Test) -> Result<()> {
    let mut db = setup(t).await;

    let count = User::all().count().exec(&mut db).await?;
    assert_eq!(count, 0);

    Ok(())
}

#[driver_test(requires(sql), scenario(crate::scenarios::two_models))]
pub async fn count_after_inserts(t: &mut Test) -> Result<()> {
    let mut db = setup(t).await;

    toasty::create!(User::[
        { name: "a" },
        { name: "b" },
        { name: "c" },
    ])
    .exec(&mut db)
    .await?;

    let count = User::all().count().exec(&mut db).await?;
    assert_eq!(count, 3);

    Ok(())
}

#[driver_test(requires(sql), scenario(crate::scenarios::two_models))]
pub async fn count_with_filter(t: &mut Test) -> Result<()> {
    let mut db = setup(t).await;

    toasty::create!(User::[
        { name: "a" },
        { name: "a" },
        { name: "b" },
    ])
    .exec(&mut db)
    .await?;

    let count = User::filter_by_name("a").count().exec(&mut db).await?;
    assert_eq!(count, 2);

    let count = User::filter_by_name("b").count().exec(&mut db).await?;
    assert_eq!(count, 1);

    let count = User::filter_by_name("c").count().exec(&mut db).await?;
    assert_eq!(count, 0);

    Ok(())
}

#[driver_test(requires(sql), scenario(crate::scenarios::two_models))]
pub async fn count_with_contradictory_filter(t: &mut Test) -> Result<()> {
    let mut db = setup(t).await;

    toasty::create!(User::[{ name: "a" }]).exec(&mut db).await?;

    t.log().clear();
    let name = User::fields().name();
    let count = User::filter(name.clone().eq("a").and(name.eq("b")))
        .count()
        .exec(&mut db)
        .await?;
    assert_eq!(count, 0);
    assert!(t.log().is_empty());

    Ok(())
}

/// Counting over an empty `IN` list returns zero without querying the
/// database, alone or combined with another filter.
#[driver_test(requires(sql), scenario(crate::scenarios::two_models))]
pub async fn count_with_empty_in_list(t: &mut Test) -> Result<()> {
    let mut db = setup(t).await;

    toasty::create!(User::[{ name: "a" }]).exec(&mut db).await?;

    t.log().clear();
    let count = User::filter(User::fields().id().in_list(Vec::<uuid::Uuid>::new()))
        .count()
        .exec(&mut db)
        .await?;
    assert_eq!(count, 0);

    let count = User::filter_by_name("a")
        .filter(User::fields().id().in_list(Vec::<uuid::Uuid>::new()))
        .count()
        .exec(&mut db)
        .await?;
    assert_eq!(count, 0);
    assert!(t.log().is_empty());

    Ok(())
}
