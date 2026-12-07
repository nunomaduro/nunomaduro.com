use super::partners::{CURRENT_SPONSORS, Sponsorship};
use askama::Template;
use domain::value_objects::{Page, Post};

const LATEST_POSTS: usize = 3;

pub struct AboutPage {
    id: String,
    title: String,
    description: String,
}

impl AboutPage {
    pub fn new() -> Self {
        Self {
            id: "about".to_string(),
            title: "nunomaduro · Open source developer, speaker, and content creator".to_string(),
            description: "Open source developer, speaker, and content creator. The creator of Pest, Collision, Termwind, and Larastan."
                .to_string(),
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}

#[derive(Template)]
#[template(path = "about.html")]
pub struct AboutTemplate {
    page: AboutPage,
    url: String,
    posts: Vec<Post>,
    sponsors: &'static [Sponsorship],
}

impl AboutTemplate {
    pub fn new(posts: Vec<Post>) -> Self {
        Self {
            page: AboutPage::new(),
            url: "/".to_string(),
            posts: posts.into_iter().take(LATEST_POSTS).collect(),
            sponsors: &CURRENT_SPONSORS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(slug: &str, title: &str, published_at: &str) -> Post {
        Post::new(
            slug.to_string(),
            title.to_string(),
            format!("the description of {title}"),
            String::new(),
            None,
            published_at.parse().unwrap(),
        )
    }

    #[test]
    fn renders_the_three_newest_posts_on_the_home_page() {
        let posts = vec![
            post("fourth", "Fourth Post Title", "April 10, 2026"),
            post("third", "Third Post Title", "March 3, 2026"),
            post("second", "Second Post Title", "February 2, 2026"),
            post("first", "First Post Title", "January 1, 2026"),
        ];

        let html = AboutTemplate::new(posts).render().unwrap();

        assert!(html.contains("Fourth Post Title"));
        assert!(html.contains("Third Post Title"));
        assert!(html.contains("Second Post Title"));
        assert!(html.contains("href=\"/posts/fourth\""));
        assert!(html.contains("April 10, 2026"));
        assert!(!html.contains("First Post Title"));
        assert!(!html.contains("href=\"/posts/first\""));
    }

    #[test]
    fn renders_the_home_page_when_no_post_exists() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();

        assert!(html.contains("No posts yet. Stay tuned."));
        assert!(!html.contains("href=\"/posts/"));
    }

    #[test]
    fn links_the_logo_of_each_current_sponsor_to_the_partners_page() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();
        let start = html.find("<a href=\"/partners\" class=\"group").unwrap();
        let link = &html[start..start + html[start..].find("</a>").unwrap()];

        assert!(link.contains(">Supported by<"));
        for sponsorship in &CURRENT_SPONSORS {
            let partner = sponsorship.partner();

            assert!(
                link.contains(&format!(
                    "src=\"{}\" alt=\"{}\"",
                    partner.logo(),
                    partner.name()
                )),
                "{}",
                partner.name()
            );
        }
        assert!(html.find(">Supported by<").unwrap() < html.find(">Latest posts<").unwrap());
    }

    #[test]
    fn writes_nunomaduro_as_one_word() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();

        assert!(
            html.contains("nunomaduro<span class=\"text-amber-500\" aria-hidden=\"true\">.</span>")
        );
        assert!(html.contains("<h1 class=\"relative text-[40px] leading-none font-bold tracking-[-0.045em] sm:text-[44px]\">nunomaduro</h1>"));
        assert!(html.contains(&format!("&copy; {} nunomaduro", crate::current_year())));
        assert!(!html.to_lowercase().contains("nuno maduro"));
    }

    #[test]
    fn anchors_the_profile_photo_to_the_bottom_left_corner_without_a_fade() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();
        let start = html.find("<img src=\"/profile.webp\"").unwrap();
        let photo = &html[start..start + html[start..].find('>').unwrap()];

        assert!(photo.contains("absolute bottom-0 left-0"));
        assert!(!photo.contains("mask-"));
        assert!(!photo.contains("gradient"));
    }

    #[test]
    fn renders_each_social_account_with_its_number() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();

        assert_eq!(html.matches("data-count>").count(), 15);
        assert!(html.contains("data-stat=\"downloads\""));
        assert!(html.contains("data-stat=\"followers\""));
        assert!(html.contains("curl -fsSL nunomaduro.com/subscribe | sh"));
        assert!(html.contains("href=\"mailto:enunomaduro@gmail.com\""));
    }

    #[test]
    fn describes_the_home_page_as_the_profile_of_nunomaduro() {
        let html = AboutTemplate::new(Vec::new()).render().unwrap();
        let graph = crate::templates::structured_data(&html);
        let profile = crate::templates::node(&graph, "ProfilePage");
        let person = crate::templates::node(&graph, "Person");

        assert!(html.contains("<link rel=\"canonical\" href=\"https://nunomaduro.com/\">"));
        assert!(html.contains(
            "<meta property=\"og:image\" content=\"https://nunomaduro.com/og/about.png\">"
        ));
        assert_eq!(profile["url"], "https://nunomaduro.com/");
        assert_eq!(
            profile["mainEntity"]["@id"],
            "https://nunomaduro.com/#person"
        );
        assert_eq!(person["givenName"], "Nuno");
        assert_eq!(person["familyName"], "Maduro");
        assert!(!html.contains("SearchAction"));
        assert!(person.get("worksFor").is_none());
        assert!(html.contains("Open source&nbsp;· Speaker&nbsp;· Content creator</p>"));
        assert!(!html.to_lowercase().contains("staff"));
    }
}
